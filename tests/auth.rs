use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn registering_logs_in_and_redirects_to_the_dashboard(app: Application) {
    let response = app
        .post("/register")
        .form(json!({
            "username": "Taylor",
            "email": "taylor@laravel.com",
            "password": "password123",
            "password_confirmation": "password123",
        }))
        .await;
    response.assert_redirect_to("/dashboard");

    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_see(r#"data-linker="dashboard""#)
        .assert_see("檔案上傳")
        .assert_see(r#"href="/dashboard""#)
        .assert_see(r#"aria-current="page""#)
        .assert_see(r#"data-component="dropdown-menu""#)
        .assert_see(r#"<a class="cg-action cg-link cg-action--ghost cg-action--neutral cg-action--md" data-component="link" href="/2""#);
}

#[laravel::test]
async fn registering_with_a_taken_email_is_rejected(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Taylor",
        email: "taylor@laravel.com",
        password: "secret"
    })
    .await?;

    app.post("/register")
        .from("/register")
        .form(json!({
            "username": "Someone",
            "email": "Taylor@Laravel.com",
            "password": "password123",
            "password_confirmation": "password123",
        }))
        .await
        .assert_redirect_back_with_errors(&["email"]);

    assert_eq!(User::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn guests_are_sent_from_the_dashboard_to_login(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn logged_in_users_are_sent_from_login_and_register_to_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@laravel.com",
        password: "secret"
    })
    .await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");
    app.get("/register")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");
    Ok(())
}

#[laravel::test]
async fn users_log_in_with_their_email(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Taylor",
        email: "taylor@laravel.com",
        password: "password123"
    })
    .await?;

    let response = app
        .post("/login")
        .form(json!({ "email": "Taylor@Laravel.com", "password": "password123", "remember": "on" }))
        .await;
    response.assert_redirect_to("/dashboard");

    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_see(r#"data-linker="dashboard""#)
        .assert_see("檔案上傳");
    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_sent_back_with_an_email_error(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Taylor",
        email: "taylor@laravel.com",
        password: "password123"
    })
    .await?;

    app.post("/login")
        .from("/login")
        .form(json!({ "email": "taylor@laravel.com", "password": "wrong" }))
        .await
        .assert_redirect_back_with_errors(&["email"]);
    Ok(())
}

#[laravel::test]
async fn logging_out_shows_a_message_on_the_welcome_page(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@laravel.com",
        password: "secret"
    })
    .await?;

    let response = app.get("/logout").acting_as(&user).await;
    response.assert_redirect_to("/");

    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_see("登出成功");
    Ok(())
}
