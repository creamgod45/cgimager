//! The dashboard's home cards and the files page's lazily loaded uploads.

use std::collections::BTreeMap;

use app::cg::Dashboard;
use app::cg::dashboard::{ARTICLE_PAGE_FRAGMENT, CLUSTER_TARGET, SEARCH_REF, article_page, cluster_page, recent_files};
use app::jobs::SyncArticleFulltext;
use app::models::{Article, Permission, User};
use cg_component::file_drop::StoredFile;
use cg_component::runtime::linker::{Args, LinkerComponent, LinkerContext};
use cg_component::runtime::render::{RenderInput, RenderMethod};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn user(name: &str, email: &str) -> laravel::Result<User> {
    create!(User {
        name: name,
        email: email,
        password: "secret"
    })
    .await
}

async fn upload(owner: &User, name: &str, r#type: &str, size: u64) -> laravel::Result<StoredFile> {
    create!(StoredFile {
        r#type: r#type,
        disk: "public",
        path: format!("filedrop/{name}"),
        filename: name,
        extension: "bin",
        store_name: name,
        original_name: name,
        size: size.to_string(),
        mime_type: "application/octet-stream",
        user_id: owner.id,
    })
    .await
}

async fn article(owner: &User, body: &str, permission: Permission, files: &[StoredFile]) -> laravel::Result<Article> {
    let article = create!(Article {
        user_id: owner.id,
        body: body,
        permission: permission,
        slug: body.to_lowercase().replace(' ', "-"),
        is_published: true,
        published_at: Some(laravel::now()),
    })
    .await?;
    article.files().attach(&files.to_vec()).await?;
    Ok(article)
}

#[laravel::test]
async fn the_dashboard_opens_the_home_page_by_default(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@laravel.com",
        password: "secret"
    })
    .await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see_html(r#"<a href="/dashboard/home" aria-current="page""#);
    Ok(())
}

#[laravel::test]
async fn the_path_selects_the_dashboard_page(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@laravel.com",
        password: "secret"
    })
    .await?;

    app.get("/dashboard/files")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see_html(r#"<a href="/dashboard/files" aria-current="page""#);
    Ok(())
}

#[laravel::test]
async fn an_unknown_dashboard_page_falls_back_to_home(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@laravel.com",
        password: "secret"
    })
    .await?;

    app.get("/dashboard/missing")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see_html(r#"<a href="/dashboard/home" aria-current="page""#);
    Ok(())
}

#[laravel::test]
async fn the_home_cards_list_public_shares(app: Application) -> laravel::Result<()> {
    let taylor = user("Taylor", "taylor@laravel.com").await?;
    let small = upload(&taylor, "small.png", "image", 2_048).await?;
    let big = upload(&taylor, "big.mp4", "video", 5_242_880).await?;
    let secret = upload(&taylor, "secret.png", "image", 99_999_999).await?;
    article(&taylor, "small share", Permission::Public, &[small]).await?;
    article(&taylor, "big share", Permission::Public, &[big]).await?;
    article(&taylor, "private share", Permission::Private, &[secret]).await?;

    let page = app.get("/dashboard/home").acting_as(&taylor).await;
    page.assert_ok()
        .assert_see("還沒有熱門統計")
        .assert_see("Taylor · 1 個檔案")
        .assert_see("5.0 MB")
        .assert_see("2.0 KB")
        .assert_dont_see("private share");

    let html = page.text();
    let largest = html.find("檔案最大分享").expect("the largest card");
    let big_at = largest + html[largest..].find("big share").expect("big share listed");
    let small_at = largest + html[largest..].find("small share").expect("small share listed");
    assert!(big_at < small_at, "the article with the larger file comes first");
    Ok(())
}

#[laravel::test]
async fn the_home_cards_say_when_nothing_is_shared(app: Application) -> laravel::Result<()> {
    let taylor = user("Taylor", "taylor@laravel.com").await?;

    app.get("/dashboard/home")
        .acting_as(&taylor)
        .await
        .assert_ok()
        .assert_see("目前還沒有公開分享。");
    Ok(())
}

#[laravel::test]
async fn the_files_page_loads_recent_uploads_after_the_page(app: Application) -> laravel::Result<()> {
    let taylor = user("Taylor", "taylor@laravel.com").await?;

    app.get("/dashboard/files")
        .acting_as(&taylor)
        .await
        .assert_ok()
        .assert_see("最近上傳的檔案")
        .assert_see_html(r#"data-render-name="recent_files""#)
        .assert_see_html(r#"data-component="skeleton""#);
    Ok(())
}

fn input(user: Option<i64>) -> RenderInput {
    RenderInput {
        method: RenderMethod::Components,
        params: Default::default(),
        target: Some("#recent-files".into()),
        url: None,
        user: user.map(|id| id.to_string()),
        locale: None,
    }
}

#[laravel::test]
async fn recent_uploads_are_the_users_own_newest_files(_app: Application) -> laravel::Result<()> {
    let taylor = user("Taylor", "taylor@laravel.com").await?;
    let other = user("Abigail", "abigail@laravel.com").await?;
    for number in 1..=9 {
        upload(&taylor, &format!("photo-{number}.png"), "image", 10).await?;
    }
    upload(&taylor, "notes.pdf", "document", 2_048).await?;
    upload(&other, "not-mine.png", "image", 10).await?;

    let html = recent_files(input(Some(taylor.id))).await?.into_string();
    assert!(
        html.contains("notes.pdf") && html.contains(r#"data-component="file""#),
        "{html}"
    );
    assert!(
        html.contains("photo-9.png") && !html.contains("photo-2.png"),
        "eight newest: {html}"
    );
    assert!(!html.contains("not-mine.png"), "{html}");

    let empty = user("Nuno", "nuno@laravel.com").await?;
    assert!(
        recent_files(input(Some(empty.id)))
            .await?
            .as_str()
            .contains("還沒有上傳的檔案")
    );
    assert!(recent_files(input(None)).await?.as_str().is_empty());
    Ok(())
}

async fn call_linker(owner: &User, method: &str, args: Value) -> laravel::Result<Value> {
    let context = LinkerContext {
        user: owner.id.to_string(),
        alias: Dashboard::ALIAS,
        instance: None,
        referer: Some("/dashboard/home".into()),
        locale: None,
    };
    let Value::Object(args) = args else {
        panic!("args must be an object");
    };
    let args: Args = args;
    Ok(Value::Object(Dashboard.call(&context, method, args).await?.to_json()))
}

#[laravel::test]
async fn the_filter_drawer_wires_linker_search_and_cluster_target(app: Application) -> laravel::Result<()> {
    let taylor = user("Taylor", "taylor@laravel.com").await?;

    app.get("/dashboard/home")
        .acting_as(&taylor)
        .await
        .assert_ok()
        .assert_see_html(r#"id="dashboard-cluster""#)
        .assert_see_html(&format!(r#"data-linker-ref-dom="{SEARCH_REF}""#))
        .assert_see_html(r#"data-linker-call="viewArticle""#)
        .assert_see_html(r#"&quot;call&quot;:&quot;searchArticles&quot;"#);
    Ok(())
}

#[laravel::test]
async fn filter_drawer_search_uses_article_fulltext_and_respects_visibility(app: Application) -> laravel::Result<()> {
    let taylor = user("Taylor", "taylor@laravel.com").await?;
    let abigail = user("Abigail", "abigail@laravel.com").await?;

    let mine_public = article(&taylor, "PostgreSQL 全文檢索教學", Permission::Public, &[]).await?;
    let mine_private = article(&taylor, "PostgreSQL 私人全文筆記", Permission::Private, &[]).await?;
    let other_public = article(&abigail, "公開的 PostgreSQL 全文案例", Permission::Public, &[]).await?;
    let other_private = article(&abigail, "別人的 PostgreSQL 秘密筆記", Permission::Private, &[]).await?;

    app.job(SyncArticleFulltext).await.assert_succeeded();

    let reply = call_linker(
        &taylor,
        "searchArticles",
        json!({ "q": "全文", "status": "", "from": "" }),
    )
    .await?;
    assert_eq!(reply["ok"], true, "{reply}");
    assert_eq!(reply["data"]["searchTotal"], 3);

    let step = &reply["pipeline"][0];
    assert_eq!(step["fn"], "dom.repeat");
    assert_eq!(step["args"]["ref"], SEARCH_REF);
    let ids: Vec<i64> = step["args"]["items"]["data"]
        .as_array()
        .expect("items array")
        .iter()
        .filter_map(|item| item["id"].as_i64())
        .collect();
    assert!(ids.contains(&mine_public.id), "{ids:?}");
    assert!(ids.contains(&mine_private.id), "{ids:?}");
    assert!(ids.contains(&other_public.id), "{ids:?}");
    assert!(!ids.contains(&other_private.id), "other user's private article leaked");

    let private_only = call_linker(
        &taylor,
        "searchArticles",
        json!({ "q": "全文", "status": "private", "from": "" }),
    )
    .await?;
    assert_eq!(private_only["data"]["searchTotal"], 1);
    assert_eq!(
        private_only["pipeline"][0]["args"]["items"]["data"][0]["id"],
        mine_private.id
    );

    let future_date = laravel::now().plus(2.days()).format("%Y-%m-%d");
    let after_future = call_linker(
        &taylor,
        "searchArticles",
        json!({ "q": "全文", "status": "", "from": future_date }),
    )
    .await?;
    assert_eq!(after_future["data"]["searchTotal"], 0);
    assert_eq!(
        after_future["pipeline"][0]["args"]["items"]["empty_message"],
        "找不到符合條件的文章。"
    );

    let bad_date = call_linker(&taylor, "searchArticles", json!({ "q": "", "from": "not-a-date" })).await?;
    assert_eq!(bad_date["ok"], false);
    assert_eq!(bad_date["kind"], "validation");
    assert!(bad_date["errors"]["from"].is_array());
    Ok(())
}

#[laravel::test]
async fn clicking_a_search_result_opens_article_view_mode_without_reload(app: Application) -> laravel::Result<()> {
    let taylor = user("Taylor", "taylor@laravel.com").await?;
    let abigail = user("Abigail", "abigail@laravel.com").await?;
    let photo = upload(&abigail, "cover.png", "image", 1_024).await?;
    let public_post = article(&abigail, "這是一篇公開文章的完整內容", Permission::Public, &[photo]).await?;
    let private_post = article(&abigail, "這是別人的私人內容", Permission::Private, &[]).await?;

    let forbidden = call_linker(&taylor, "viewArticle", json!({ "article": private_post.id })).await?;
    assert_eq!(forbidden["ok"], false);

    let reply = call_linker(&taylor, "viewArticle", json!({ "article": public_post.id })).await?;
    assert_eq!(reply["ok"], true, "{reply}");
    assert_eq!(reply["data"]["activeArticle"], public_post.id);
    assert_eq!(reply["pipeline"][0]["fn"], "render.fragment");
    assert_eq!(reply["pipeline"][0]["args"]["target"], format!("#{CLUSTER_TARGET}"));
    assert_eq!(reply["pipeline"][0]["args"]["name"], ARTICLE_PAGE_FRAGMENT);
    assert_eq!(
        reply["pipeline"][0]["args"]["params"]["article"],
        public_post.id.to_string()
    );
    assert_eq!(reply["pipeline"][1]["fn"], "state.set");
    assert_eq!(reply["pipeline"][1]["args"]["scope"], "filter-schema");
    assert_eq!(reply["pipeline"][1]["args"]["key"], "filters");
    assert_eq!(reply["pipeline"][1]["args"]["value"], false);

    let mut params = BTreeMap::new();
    params.insert("article".to_owned(), public_post.id.to_string());
    let fragment_html = article_page(RenderInput {
        method: RenderMethod::Components,
        params,
        target: Some(format!("#{CLUSTER_TARGET}")),
        url: Some("/dashboard/home".into()),
        user: Some(taylor.id.to_string()),
        locale: None,
    })
    .await?
    .into_string();

    assert!(
        fragment_html.contains(r#"data-active-page="article""#),
        "{fragment_html}"
    );
    assert!(fragment_html.contains("文章檢視"), "{fragment_html}");
    assert!(fragment_html.contains("這是一篇公開文章的完整內容"), "{fragment_html}");
    assert!(fragment_html.contains("cover.png"), "{fragment_html}");
    assert!(
        fragment_html.contains(r#"data-render-name="dashboard.cluster_page""#),
        "{fragment_html}"
    );

    let mut back_params = BTreeMap::new();
    back_params.insert("page".to_owned(), "home".to_owned());
    let back_html = cluster_page(RenderInput {
        method: RenderMethod::Components,
        params: back_params,
        target: Some(format!("#{CLUSTER_TARGET}")),
        url: Some("/dashboard/home".into()),
        user: Some(taylor.id.to_string()),
        locale: None,
    })
    .await?
    .into_string();
    assert!(back_html.contains(r#"data-active-page="home""#), "{back_html}");

    app.get(format!("/dashboard/article?id={}", public_post.id))
        .acting_as(&taylor)
        .await
        .assert_ok()
        .assert_see("文章檢視")
        .assert_see("這是一篇公開文章的完整內容");
    Ok(())
}
