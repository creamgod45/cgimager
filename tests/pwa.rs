use laravel::testing::prelude::*;

#[laravel::test]
async fn pages_advertise_pwa_manifest_and_icons(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see(r#"<link rel="manifest" href="/manifest.webmanifest">"#)
        .assert_see(r#"<link rel="apple-touch-icon" href="/icons/apple-touch-icon.png">"#)
        .assert_see(r##"<meta name="theme-color" content="#0f172a">"##);
}

#[laravel::test]
async fn pwa_static_assets_are_served(app: Application) -> laravel::Result<()> {
    let manifest = app.get("/manifest.webmanifest").await;
    manifest.assert_ok();
    let json: serde_json::Value = serde_json::from_str(&manifest.text())?;
    assert_eq!(json["display"], "standalone");
    assert_eq!(json["start_url"], "/dashboard");

    app.get("/sw.js").await.assert_ok().assert_see("/offline.html");
    app.get("/offline.html").await.assert_ok().assert_see("離線");
    app.get("/icons/icon-192.png").await.assert_ok();
    app.get("/icons/icon-512.png").await.assert_ok();
    app.get("/icons/icon-maskable-512.png").await.assert_ok();
    app.get("/icons/apple-touch-icon.png").await.assert_ok();
    Ok(())
}
