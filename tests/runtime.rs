//! The render and Linker endpoints answer the PHP JavaScript runtime with the PHP wire format.

use app::models::User;
use cg_component::runtime::endpoints;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user() -> laravel::Result<User> {
    create!(User {
        name: "Taylor",
        email: "taylor@laravel.com",
        password: "password"
    })
    .await
}

#[laravel::test]
async fn a_render_token_renders_once_and_is_replaced(app: Application) {
    let url = endpoints::render_url();
    let form = json!({ "name": "clock", "method": "components", "key": "first", "params[label]": "現在" });

    let first = app
        .post(&url)
        .with_session(json!({ "cg_render_before": ["first"] }))
        .form(&form)
        .await;
    first
        .assert_ok()
        .assert_json(json!({ "method": "components", "name": "clock", "target": null }))
        .assert_json_path_where("html", |html: String| html.contains("現在："))
        .assert_json_path_where("key", |key: String| key.len() == 64)
        .assert_json_path_where("fingerprint", |fingerprint: String| !fingerprint.is_empty());

    // The same token again: consumed.
    app.post(&url)
        .with_cookies_from(&first)
        .form(&form)
        .await
        .assert_status(419);

    // The replacement token works, and an unchanged fragment comes back without html.
    let body = first.json();
    let again = json!({
        "name": "clock", "method": "components", "params[label]": "現在",
        "key": body["key"], "fingerprint": body["fingerprint"],
    });
    let second = app.post(&url).with_cookies_from(&first).form(&again).await;
    second.assert_ok();
    // The clock shows seconds: unchanged only when both requests fall in the same second.
    if second.json()["unchanged"] == true {
        second.assert_json_missing_path("html");
    }
}

#[laravel::test]
async fn render_requests_are_validated(app: Application) {
    app.post(endpoints::render_url())
        .with_session(json!({ "cg_render_before": ["k"] }))
        .form(json!({ "name": "nope", "method": "eval", "key": "k" }))
        .await
        .assert_status(422)
        .assert_json_path_where("errors", |errors: serde_json::Value| {
            errors.get("name").is_some() && errors.get("method").is_some()
        });
}

#[laravel::test]
async fn the_token_endpoint_issues_a_fresh_token(app: Application) {
    app.post(endpoints::render_token_url())
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store, private")
        .assert_json_path_where("key", |key: String| key.len() == 64);
}

#[laravel::test]
async fn endpoints_under_another_prefix_do_not_exist(app: Application) {
    app.post("/0123456789abcdef/render/token").await.assert_not_found();
}

#[laravel::test]
async fn linker_calls_need_a_user_and_a_valid_body(app: Application) -> laravel::Result<()> {
    app.post(endpoints::linker_url())
        .json(json!({ "component": "counter", "instance": "x", "rev": 0, "method": "increment" }))
        .await
        .assert_status(401)
        .assert_json(json!({ "ok": false, "kind": "policy" }));

    let user = user().await?;
    app.post(endpoints::linker_url())
        .acting_as(&user)
        .json(json!({ "component": "Counter!", "instance": "x", "rev": -1, "method": "1x" }))
        .await
        .assert_status(422)
        .assert_json_path_where("errors", |errors: serde_json::Value| {
            ["component", "rev", "method"]
                .iter()
                .all(|field| errors.get(field).is_some())
        });

    app.post(endpoints::linker_url())
        .acting_as(&user)
        .json(json!({ "component": "missing", "instance": "x", "rev": 0, "method": "go" }))
        .await
        .assert_not_found();

    Ok(())
}
