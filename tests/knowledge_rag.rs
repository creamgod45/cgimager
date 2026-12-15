use app::cg::Dashboard;
use app::jobs::{IndexFileFulltext, IndexKnowledgeEmbeddings, SyncArticleFulltext};
use app::models::{Article, Permission, User};
use cg_component::file_drop::StoredFile;
use cg_component::runtime::linker::{Args, LinkerComponent, LinkerContext};
use laravel::http::client;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn create_user(name: &str, email: &str) -> laravel::Result<User> {
    create!(User {
        name: name,
        email: email,
        password: "secret"
    })
    .await
}

async fn store_markdown_file(owner: &User, name: &str, content: &str) -> laravel::Result<StoredFile> {
    let path = format!("filedrop/{name}");
    storage::disk("public")?.put(&path, content.as_bytes().to_vec()).await?;
    create!(StoredFile {
        r#type: "document",
        disk: "public",
        path: path,
        filename: name,
        extension: "md",
        store_name: name,
        original_name: name,
        size: content.len().to_string(),
        mime_type: "text/markdown",
        user_id: owner.id,
    })
    .await
}

fn linker_context(user: &User) -> LinkerContext {
    LinkerContext {
        user: user.id.to_string(),
        alias: Dashboard::ALIAS,
        instance: None,
        referer: Some("/dashboard/home".into()),
        locale: None,
    }
}

#[laravel::test]
async fn ask_knowledge_retrieves_visible_articles_and_attachments_and_strips_think_tags(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let alice = create_user("Alice", "alice-rag@example.com").await?;
    let bob = create_user("Bob", "bob-rag@example.com").await?;

    let guide_file = store_markdown_file(
        &alice,
        "deploy-guide.md",
        "# 本機部署筆記\nDeepSeek-OCR-2 在 Apple Silicon 上透過 mlx-vlm 啟用 Metal GPU 加速。",
    )
    .await?;
    let alice_article = create!(Article {
        user_id: alice.id,
        body: "這是我的本機知識庫部署整理。".to_owned(),
        permission: Permission::Private,
        slug: "alice-rag-deploy".to_owned(),
        is_published: true,
        published_at: Some(laravel::now()),
    })
    .await?;
    alice_article.files().attach(std::slice::from_ref(&guide_file)).await?;

    let _bob_private = create!(Article {
        user_id: bob.id,
        body: "機密內容：Bob 私人的 mlx-vlm 金鑰 XYZ-9999。".to_owned(),
        permission: Permission::Private,
        slug: "bob-rag-secret".to_owned(),
        is_published: true,
        published_at: Some(laravel::now()),
    })
    .await?;

    let http = client::fake()
        .with("*/health", json!({ "status": "healthy", "model_ready": true }))
        .with(
            "*/chat/completions",
            json!({
                "choices": [
                    {
                        "message": {
                            "content": "<think>檢查來源 [1] 的附件內容</think>\n\n根據 [1]，DeepSeek-OCR-2 可透過 mlx-vlm 在 Apple Silicon 上使用 Metal GPU 加速。"
                        }
                    }
                ]
            }),
        );

    app.job(SyncArticleFulltext).await.assert_succeeded();
    app.job(IndexFileFulltext {
        file_ids: vec![guide_file.id],
    })
    .await
    .assert_succeeded();

    let mut component = Dashboard;
    let context = linker_context(&alice);
    let mut args = Args::new();
    args.insert("question".to_owned(), json!("mlx-vlm 部署 Metal"));

    let response = component.call(&context, "askKnowledge", args).await?;
    let body = response.to_json();

    assert_eq!(body.get("ok"), Some(&Value::Bool(true)));
    let data = body.get("data").and_then(Value::as_object).expect("response data");
    assert_eq!(data.get("aiSources"), Some(&json!(1)));
    let answer = data.get("aiAnswer").and_then(Value::as_str).expect("aiAnswer");
    assert!(!answer.contains("<think>"));
    assert!(answer.contains("Metal GPU 加速"));

    let pipeline = body.get("pipeline").and_then(Value::as_array).expect("pipeline");
    let repeat_args = pipeline
        .iter()
        .find(|step| step.get("fn").and_then(Value::as_str) == Some("dom.repeat"))
        .and_then(|step| step.get("args"))
        .expect("dom.repeat step");
    assert_eq!(repeat_args.get("ref"), Some(&json!("askKnowledge")));
    let source_items = repeat_args["items"]["data"].as_array().expect("source items");
    assert_eq!(source_items.len(), 1);
    assert_eq!(source_items[0]["article_id"], json!(alice_article.id));
    assert!(
        source_items[0]["attachment_summary"]
            .as_str()
            .unwrap_or_default()
            .contains("deploy-guide.md")
    );

    let recorded = http.recorded();
    let completion_req = recorded
        .iter()
        .find(|(req, _)| req.url().ends_with("/chat/completions"))
        .expect("chat completions request");
    let sent_body = String::from_utf8_lossy(completion_req.0.body());
    let sent_json: Value = serde_json::from_str(&sent_body).expect("valid chat completions json");
    assert_eq!(sent_json["tool_choice"], json!("none"));
    assert!(sent_json.get("tools").is_none());
    assert!(sent_body.contains("deploy-guide.md"));
    assert!(sent_body.contains("DeepSeek-OCR-2"));
    assert!(!sent_body.contains("XYZ-9999"));

    Ok(())
}

#[laravel::test]
async fn ask_knowledge_reports_not_ready_while_mlx_model_is_downloading(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let alice = create_user("Alice", "alice-loading-rag@example.com").await?;

    let http = client::fake()
        .with(
            "*/health",
            json!({
                "status": "healthy",
                "model_ready": false,
                "preload_in_progress": false,
                "model_load_progress": {
                    "stage": "resolving_model",
                    "model": "mlx-community/Qwen3-4B-4bit"
                }
            }),
        )
        .with("*/chat/completions", json!({}));

    let article = create!(Article {
        user_id: alice.id,
        body: "Redshift 工作坊重點筆記。".to_owned(),
        permission: Permission::Private,
        slug: "alice-loading-redshift".to_owned(),
        is_published: true,
        published_at: Some(laravel::now()),
    })
    .await?;
    app.job(SyncArticleFulltext).await.assert_succeeded();

    let mut component = Dashboard;
    let context = linker_context(&alice);
    let mut args = Args::new();
    args.insert("question".to_owned(), json!("Redshift"));

    let response = component.call(&context, "askKnowledge", args).await?;
    let body = response.to_json();

    assert_eq!(body.get("ok"), Some(&Value::Bool(true)));
    assert_eq!(body["data"]["aiSources"], json!(1));
    let answer = body["data"]["aiAnswer"].as_str().unwrap_or_default();
    assert!(answer.contains("尚未準備好"));
    assert!(answer.contains("Qwen3-4B-4bit"));
    assert_eq!(
        body["pipeline"][0]["args"]["items"]["data"][0]["article_id"],
        json!(article.id)
    );
    assert!(
        !http
            .recorded()
            .iter()
            .any(|(req, _)| req.url().ends_with("/chat/completions"))
    );

    Ok(())
}

#[laravel::test]
async fn ask_knowledge_returns_empty_notice_without_calling_llm_when_no_sources_match(
    _app: Application,
) -> laravel::Result<()> {
    let alice = create_user("Alice", "alice-empty-rag@example.com").await?;
    let http = client::fake().with("*/chat/completions", json!({}));

    let mut component = Dashboard;
    let context = linker_context(&alice);
    let mut args = Args::new();
    args.insert("question".to_owned(), json!("不存在的太空船引擎規格"));

    let response = component.call(&context, "askKnowledge", args).await?;
    let body = response.to_json();

    assert_eq!(body.get("ok"), Some(&Value::Bool(true)));
    assert_eq!(body["data"]["aiSources"], json!(0));
    assert!(body["data"]["aiAnswer"].as_str().unwrap_or_default().contains("找不到"));
    assert!(http.recorded().is_empty());

    Ok(())
}

#[laravel::test]
async fn ask_knowledge_validates_empty_question(_app: Application) -> laravel::Result<()> {
    let alice = create_user("Alice", "alice-val-rag@example.com").await?;

    let mut component = Dashboard;
    let context = linker_context(&alice);
    let mut args = Args::new();
    args.insert("question".to_owned(), json!("   "));

    let response = component.call(&context, "askKnowledge", args).await?;
    let body = response.to_json();

    assert_eq!(body.get("ok"), Some(&Value::Bool(false)));
    assert_eq!(body.get("kind"), Some(&json!("validation")));
    assert!(body["errors"].get("question").is_some());

    Ok(())
}

#[laravel::test]
async fn dashboard_page_renders_ai_knowledge_drawer(app: Application) -> laravel::Result<()> {
    let alice = create_user("Alice", "alice-drawer@example.com").await?;

    let response = app.get("/dashboard").acting_as(&alice).await;
    response.assert_ok();
    let html = response.text();
    assert!(html.contains("AI 知識庫問答"));
    assert!(html.contains("askKnowledge"));
    assert!(html.contains(r#"data-linker-ref-meta="askKnowledge:answer""#));

    Ok(())
}

fn unit_vector(dim: usize, hot_index: usize) -> Vec<f32> {
    let mut vec = vec![0.0_f32; dim];
    vec[hot_index] = 1.0;
    vec
}

#[laravel::test]
async fn ask_knowledge_hybrid_search_finds_semantic_match_without_shared_keywords(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let alice = create_user("Alice", "alice-hybrid-rag@example.com").await?;
    let bob = create_user("Bob", "bob-hybrid-rag@example.com").await?;

    let alice_article = create!(Article {
        user_id: alice.id,
        body: "雲端資料倉儲 Redshift 查詢加速與分區設計筆記。".to_owned(),
        permission: Permission::Private,
        slug: "alice-hybrid-warehouse".to_owned(),
        is_published: true,
        published_at: Some(laravel::now()),
    })
    .await?;

    let bob_article = create!(Article {
        user_id: bob.id,
        body: "Bob 私人備忘錄：完全不可外洩的秘密分區金鑰 SECRET-BOB。".to_owned(),
        permission: Permission::Private,
        slug: "bob-hybrid-secret".to_owned(),
        is_published: true,
        published_at: Some(laravel::now()),
    })
    .await?;

    let vec_topic = unit_vector(1024, 0);
    let http = client::fake()
        .with(
            "*/embeddings",
            json!({
                "object": "list",
                "data": [{ "object": "embedding", "index": 0, "embedding": vec_topic }]
            }),
        )
        .with("*/health", json!({ "status": "healthy", "model_ready": true }))
        .with(
            "*/chat/completions",
            json!({
                "choices": [{
                    "message": { "content": "根據 [1]，可透過資料倉儲分區設計提升報表效能。" }
                }]
            }),
        );

    app.job(SyncArticleFulltext).await.assert_succeeded();
    app.job(IndexKnowledgeEmbeddings {
        source_type: "article".to_owned(),
        source_id: alice_article.id,
    })
    .await
    .assert_succeeded();
    app.job(IndexKnowledgeEmbeddings {
        source_type: "article".to_owned(),
        source_id: bob_article.id,
    })
    .await
    .assert_succeeded();

    let mut component = Dashboard;
    let context = linker_context(&alice);
    let mut args = Args::new();
    // Zero lexical overlap with "雲端資料倉儲 Redshift 查詢加速與分區設計筆記" — must match semantically via vectors.
    args.insert("question".to_owned(), json!("如何改善大型報表慢速問題？"));

    let response = component.call(&context, "askKnowledge", args).await?;
    let body = response.to_json();

    assert_eq!(body.get("ok"), Some(&Value::Bool(true)));
    assert_eq!(body["data"]["aiSearchMode"], json!("hybrid"));
    assert_eq!(body["data"]["aiSources"], json!(1));
    assert_eq!(
        body["pipeline"][0]["args"]["items"]["data"][0]["article_id"],
        json!(alice_article.id)
    );
    assert!(
        body["pipeline"][0]["args"]["items"]["model"]
            .as_str()
            .unwrap_or_default()
            .contains("Hybrid")
    );

    let completion_req = http
        .recorded()
        .into_iter()
        .find(|(req, _)| req.url().ends_with("/chat/completions"))
        .expect("chat completions called");
    let sent_body = String::from_utf8_lossy(completion_req.0.body());
    assert!(sent_body.contains("Redshift"));
    assert!(!sent_body.contains("SECRET-BOB"));

    Ok(())
}
