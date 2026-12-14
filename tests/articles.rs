//! The dashboard's "建立文章" modal: `Dashboard::store` validates, then creates an article with
//! the files the user uploaded through FileDrop.

use app::cg::Dashboard;
use app::models::{Article, Permission, User};
use cg_component::file_drop::StoredFile;
use cg_component::runtime::linker::{Args, LinkerComponent, LinkerContext};
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn user(email: &str) -> laravel::Result<User> {
    create!(User {
        name: "Taylor",
        email: email,
        password: "secret"
    })
    .await
}

async fn upload(owner: &User, name: &str) -> laravel::Result<StoredFile> {
    create!(StoredFile {
        r#type: "image",
        disk: "public",
        path: format!("filedrop/{name}"),
        filename: name,
        extension: "png",
        store_name: name,
        original_name: name,
        size: "10",
        mime_type: "image/png",
        user_id: owner.id,
    })
    .await
}

async fn store(owner: &User, args: Value) -> laravel::Result<Value> {
    call(owner, "store", args).await
}

async fn call(owner: &User, method: &str, args: Value) -> laravel::Result<Value> {
    let context = LinkerContext {
        user: owner.id.to_string(),
        alias: Dashboard::ALIAS,
        instance: None,
        referer: Some("/dashboard/home".into()),
        locale: None,
    };
    let Value::Object(args) = args else {
        panic!("args must be an object")
    };
    let args: Args = args;
    Ok(Value::Object(Dashboard.call(&context, method, args).await?.to_json()))
}

#[laravel::test]
async fn the_modal_creates_an_article_with_the_uploaded_files(_app: Application) -> laravel::Result<()> {
    let owner = user("taylor@laravel.com").await?;
    let first = upload(&owner, "a.png").await?;
    let second = upload(&owner, "b.png").await?;

    let reply = store(
        &owner,
        json!({
            "body": "第一篇文章",
            "permission": "limited_access",
            "attachments": [first.id.to_string(), second.id.to_string()],
        }),
    )
    .await?;

    assert_eq!(reply["ok"], true, "{reply}");
    let article = Article::query().first().await?.expect("an article");
    assert_eq!(article.user_id, owner.id);
    assert_eq!(article.body, "第一篇文章");
    assert_eq!(article.permission, Permission::LimitedAccess);
    assert!(article.is_published);
    let files: Vec<i64> = article.files().get().await?.iter().map(|file| file.id).collect();
    assert_eq!(files, [first.id, second.id]);
    Ok(())
}

#[laravel::test]
async fn invalid_fields_come_back_as_field_errors(_app: Application) -> laravel::Result<()> {
    let owner = user("taylor@laravel.com").await?;

    let reply = store(&owner, json!({ "body": "嗨", "permission": "everyone" })).await?;

    assert_eq!(reply["ok"], false, "{reply}");
    assert_eq!(reply["errors"]["body"][0], "文章內容至少要 3 個字。");
    assert_eq!(reply["errors"]["permission"][0], "請選擇有效的權限。");
    assert_eq!(reply["errors"]["attachments"][0], "請先上傳至少一個檔案。");
    assert_eq!(Article::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn files_of_another_user_are_refused(_app: Application) -> laravel::Result<()> {
    let owner = user("taylor@laravel.com").await?;
    let stranger = user("jess@laravel.com").await?;
    let theirs = upload(&stranger, "theirs.png").await?;

    let reply = store(
        &owner,
        json!({ "body": "借別人的檔案", "permission": "public", "attachments": [theirs.id.to_string()] }),
    )
    .await?;

    assert_eq!(reply["ok"], false, "{reply}");
    assert!(reply["errors"]["attachments"].is_array(), "{reply}");
    assert_eq!(Article::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn the_dashboard_puts_the_modal_inside_the_upload_form(app: Application) -> laravel::Result<()> {
    let owner = user("taylor@laravel.com").await?;

    let page = app.get("/dashboard").acting_as(&owner).await;
    page.assert_ok()
        .assert_see_html(r#"data-linker="dashboard""#)
        .assert_see_html(r#"<div id="article-files"><div class="cg-filedrop"#);

    let html = page.text();
    let form = html.find(r#"id="create-article""#).expect("the article form");
    let modal = html.find(r#"data-modal="createFileForm""#).expect("the modal");
    let form_end = form + html[form..].find("</form>").expect("form closes");
    assert!(form < modal && modal < form_end, "the modal must sit inside the form");
    Ok(())
}

#[laravel::test]
async fn the_files_page_pages_through_the_users_articles(app: Application) -> laravel::Result<()> {
    let owner = user("taylor@laravel.com").await?;
    for number in 1..=7 {
        create!(Article {
            user_id: owner.id,
            body: format!("文章 {number}"),
            permission: Permission::Public,
            slug: format!("article-{number}"),
            is_published: true,
        })
        .await?;
    }

    let first = app.get("/dashboard/files").acting_as(&owner).await;
    first
        .assert_ok()
        .assert_see_html(r#"data-component="pagination""#)
        .assert_see_html(r#"href="/dashboard/files?page=2""#)
        .assert_see("1–5 / 7")
        .assert_see("文章 7")
        .assert_dont_see("文章 2");

    app.get("/dashboard/files?page=2")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("6–7 / 7")
        .assert_see("文章 1")
        .assert_dont_see("文章 7");
    Ok(())
}

async fn article(owner: &User, body: &str) -> laravel::Result<Article> {
    create!(Article {
        user_id: owner.id,
        body: body,
        permission: Permission::Public,
        slug: laravel::str::random(16).to_lowercase(),
        is_published: true,
    })
    .await
}

#[laravel::test]
async fn the_files_page_binds_delete_to_each_article(app: Application) -> laravel::Result<()> {
    let owner = user("taylor@laravel.com").await?;
    let article = article(&owner, "要刪的文章").await?;

    app.get("/dashboard/files")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see_html(&format!(r#"id="article-{}""#, article.id))
        .assert_see_html(&format!(r#"&quot;call&quot;:&quot;deleteArticle&quot;,&quot;on&quot;:&quot;click&quot;,&quot;args&quot;:{{&quot;article&quot;:{}}}"#, article.id));
    Ok(())
}

#[laravel::test]
async fn the_owner_deletes_an_article_with_its_files(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let owner = user("taylor@laravel.com").await?;
    let file = upload(&owner, "a.png").await?;
    storage::disk("public")?.put(&file.path, "png").await?;
    let article = article(&owner, "要刪的文章").await?;
    article.files().attach(&[file]).await?;
    let id = article.id;

    let reply = call(&owner, "deleteArticle", json!({ "article": id })).await?;

    assert_eq!(reply["ok"], true, "{reply}");
    assert!(reply.to_string().contains(&format!("#article-{id}")), "{reply}");
    assert_eq!(Article::query().count().await?, 0);
    assert_eq!(StoredFile::query().count().await?, 0);
    disk.assert_missing("filedrop/a.png").await;
    Ok(())
}

#[laravel::test]
async fn a_file_another_article_uses_is_kept(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let owner = user("taylor@laravel.com").await?;
    let file = upload(&owner, "shared.png").await?;
    storage::disk("public")?.put(&file.path, "png").await?;
    let doomed = article(&owner, "要刪的文章").await?;
    let kept = article(&owner, "留下的文章").await?;
    doomed.files().attach(std::slice::from_ref(&file)).await?;
    kept.files().attach(&[file]).await?;

    let reply = call(&owner, "deleteArticle", json!({ "article": doomed.id })).await?;

    assert_eq!(reply["ok"], true, "{reply}");
    assert_eq!(StoredFile::query().count().await?, 1);
    assert_eq!(kept.files().get().await?.len(), 1);
    disk.assert_exists("filedrop/shared.png").await;
    Ok(())
}

#[laravel::test]
async fn another_users_article_is_not_deleted(_app: Application) -> laravel::Result<()> {
    let owner = user("taylor@laravel.com").await?;
    let stranger = user("jess@laravel.com").await?;
    let theirs = article(&stranger, "別人的文章").await?;

    let reply = call(&owner, "deleteArticle", json!({ "article": theirs.id })).await?;

    assert_eq!(reply["ok"], false, "{reply}");
    assert_eq!(Article::query().count().await?, 1);
    Ok(())
}
