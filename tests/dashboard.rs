use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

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
