//! The dashboard's home cards and the files page's lazily loaded uploads.

use app::cg::dashboard::recent_files;
use app::models::{Article, Permission, User};
use cg_component::file_drop::StoredFile;
use cg_component::runtime::render::{RenderInput, RenderMethod};
use laravel::model::create;
use laravel::testing::prelude::*;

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
