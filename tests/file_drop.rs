//! FileDrop's chunked upload endpoints, registered by `cg_component::runtime::routes`.

use app::models::User;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

async fn user(email: &str) -> laravel::Result<User> {
    create!(User {
        name: "Taylor",
        email: email,
        password: "secret"
    })
    .await
}

#[laravel::test]
async fn a_file_uploads_in_chunks_and_is_recorded(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let owner = user("taylor@laravel.com").await?;

    let init = app
        .post("/file-drop/init")
        .acting_as(&owner)
        .form([("name", "Report.PDF"), ("size", "10"), ("mime", "application/pdf")])
        .await;
    init.assert_ok().assert_json_path("offset", 0);
    let upload_id = init.json()["uploadId"].as_str().unwrap().to_owned();
    let token = init.json()["token"].as_str().unwrap().to_owned();

    let first = app
        .post("/file-drop/chunk")
        .acting_as(&owner)
        .with_cookies_from(&init)
        .form([
            ("uploadId", upload_id.as_str()),
            ("token", token.as_str()),
            ("offset", "0"),
        ])
        .attach("chunk", Attachment::from_data(b"hello".to_vec(), "blob"))
        .await;
    first
        .assert_ok()
        .assert_json_path("offset", 5)
        .assert_json_path("done", false);

    // 重送同一塊：位置不同步，回報真正的 offset 讓前端續傳
    app.post("/file-drop/chunk")
        .acting_as(&owner)
        .with_cookies_from(&first)
        .form([
            ("uploadId", upload_id.as_str()),
            ("token", token.as_str()),
            ("offset", "0"),
        ])
        .attach("chunk", Attachment::from_data(b"hello".to_vec(), "blob"))
        .await
        .assert_status(409)
        .assert_json_path("offset", 5);

    let second = app
        .post("/file-drop/chunk")
        .acting_as(&owner)
        .with_cookies_from(&first)
        .form([
            ("uploadId", upload_id.as_str()),
            ("token", token.as_str()),
            ("offset", "5"),
        ])
        .attach("chunk", Attachment::from_data(b"world".to_vec(), "blob"))
        .await;
    second
        .assert_ok()
        .assert_json_path("offset", 10)
        .assert_json_path("done", true);

    let complete = app
        .post("/file-drop/complete")
        .acting_as(&owner)
        .with_cookies_from(&second)
        .form([
            ("uploadId", upload_id.as_str()),
            ("token", token.as_str()),
            ("displayName", "年度報表.pdf"),
        ])
        .await;
    complete
        .assert_ok()
        .assert_json_path("name", "年度報表.pdf")
        .assert_json_path("size", 10)
        .assert_json_path("mime", "application/pdf");

    let url = complete.json()["url"].as_str().unwrap().to_owned();
    let path = url.trim_start_matches("/storage/");
    assert!(path.starts_with("filedrop/files/") && path.ends_with(".pdf"), "{path}");
    assert_eq!(disk.get(path).await?, "helloworld");
    app.assert_database_has(
        "file",
        json!({ "id": complete.json()["id"], "original_name": "年度報表.pdf", "type": "document", "size": "10" }),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn a_chunk_needs_the_ticket_it_was_issued(app: Application) -> laravel::Result<()> {
    let owner = user("taylor@laravel.com").await?;
    let init = app
        .post("/file-drop/init")
        .acting_as(&owner)
        .form([("name", "a.txt"), ("size", "3")])
        .await;
    let upload_id = init.json()["uploadId"].as_str().unwrap().to_owned();

    app.post("/file-drop/chunk")
        .acting_as(&owner)
        .with_cookies_from(&init)
        .form([("uploadId", upload_id.as_str()), ("token", "forged"), ("offset", "0")])
        .attach("chunk", Attachment::from_data(b"abc".to_vec(), "blob"))
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn a_chunk_cannot_grow_past_the_declared_size(app: Application) -> laravel::Result<()> {
    let owner = user("taylor@laravel.com").await?;
    let init = app
        .post("/file-drop/init")
        .acting_as(&owner)
        .form([("name", "a.txt"), ("size", "3")])
        .await;
    let upload_id = init.json()["uploadId"].as_str().unwrap().to_owned();
    let token = init.json()["token"].as_str().unwrap().to_owned();

    app.post("/file-drop/chunk")
        .acting_as(&owner)
        .with_cookies_from(&init)
        .form([
            ("uploadId", upload_id.as_str()),
            ("token", token.as_str()),
            ("offset", "0"),
        ])
        .attach("chunk", Attachment::from_data(b"abcdef".to_vec(), "blob"))
        .await
        .assert_status(422);

    app.post("/file-drop/abort")
        .acting_as(&owner)
        .with_cookies_from(&init)
        .form([("uploadId", upload_id.as_str()), ("token", token.as_str())])
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn only_the_owner_removes_a_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    disk.put("filedrop/files/x.txt", "x").await?;
    let owner = user("taylor@laravel.com").await?;
    let stranger = user("abigail@laravel.com").await?;
    let file = create!(cg_component::file_drop::StoredFile {
        r#type: "document",
        disk: "public",
        path: "filedrop/files/x.txt",
        filename: "x.txt",
        extension: "txt",
        store_name: "x.txt",
        original_name: "x.txt",
        size: "1",
        mime_type: "text/plain",
        user_id: owner.id,
    })
    .await?;
    let id = file.id.to_string();

    app.post("/file-drop/remove")
        .acting_as(&stranger)
        .form([("id", id.as_str())])
        .await
        .assert_status(403);
    app.post("/file-drop/remove")
        .acting_as(&owner)
        .form([("id", id.as_str())])
        .await
        .assert_ok();

    app.assert_database_missing("file", json!({ "id": file.id })).await;
    assert!(!disk.exists("filedrop/files/x.txt").await?);
    Ok(())
}

#[laravel::test]
async fn guests_cannot_upload(app: Application) {
    // The browser's uploader asks for JSON, so a guest gets 401 rather than the login redirect.
    app.post("/file-drop/init")
        .header("accept", "application/json")
        .form([("name", "a.txt"), ("size", "3")])
        .await
        .assert_status(401);
}

#[laravel::test]
async fn status_reports_the_capacity(app: Application) {
    app.get("/file-drop/status")
        .await
        .assert_ok()
        .assert_json_path("busy", false)
        .assert_json_path("capacity", 8);
}

async fn stored(owner: &User, name: &str) -> laravel::Result<cg_component::file_drop::StoredFile> {
    create!(cg_component::file_drop::StoredFile {
        r#type: "document",
        disk: "public",
        path: format!("filedrop/files/{name}"),
        filename: name,
        extension: "pdf",
        store_name: name,
        original_name: name,
        size: "1",
        mime_type: "application/pdf",
        user_id: owner.id,
    })
    .await
}

#[laravel::test]
async fn submitted_ids_load_only_the_users_own_files(_app: Application) -> laravel::Result<()> {
    let owner = user("taylor@laravel.com").await?;
    let stranger = user("abigail@laravel.com").await?;
    let mine = stored(&owner, "mine.pdf").await?;
    let theirs = stored(&stranger, "theirs.pdf").await?;

    let files = cg_component::file_drop::StoredFile::owned(&[mine.id, theirs.id, 9999], &owner).await?;
    assert_eq!(files.iter().map(|file| file.id).collect::<Vec<_>>(), [mine.id]);
    assert!(
        cg_component::file_drop::StoredFile::owned(&[], &owner)
            .await?
            .is_empty()
    );
    Ok(())
}
