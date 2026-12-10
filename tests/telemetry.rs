use app::models::User;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

fn sample_window() -> serde_json::Value {
    serde_json::from_str(
        r#"{
            "session_id": "sess-001",
            "page_path": "/dashboard/home?token=secret#top",
            "local_hour": 17,
            "local_dow": 4,
            "tz_offset_min": -480,
            "window_ms": 15000,
            "viewport_w": 1440,
            "viewport_h": 900,
            "dpr": 2.0,
            "pointer_type": "mouse",
            "key_count": 24,
            "backspace_ratio": 0.083,
            "dwell_median": 84.5,
            "dwell_iqr": 21.0,
            "dwell_mean": 86.2,
            "dwell_std": 14.3,
            "flight_median": 142.0,
            "flight_iqr": 45.0,
            "flight_mean": 155.1,
            "flight_std": 38.4,
            "digraph_p90": 240.0,
            "paste_count": 1,
            "pointer_samples": 62,
            "pointer_speed_median": 0.42,
            "pointer_speed_iqr": 0.18,
            "pointer_speed_p90": 0.91,
            "pointer_accel_mean": 0.015,
            "pointer_accel_std": 0.008,
            "pointer_curvature_mean": 0.31,
            "pointer_straightness": 0.74,
            "click_count": 3,
            "click_hold_median": 92.0,
            "click_hold_iqr": 12.0,
            "click_hesitation_median": 310.0,
            "scroll_count": 8,
            "scroll_speed_median": 0.85,
            "scroll_speed_iqr": 0.25,
            "scroll_dir_changes": 2,
            "first_action_ms": 1280,
            "focus_switches": 3,
            "tab_nav_ratio": 0.333,
            "idle_ratio": 0.2,
            "action_sequence": ["move", "click", "focus", "type", "invalid_event", "scroll"]
        }"#,
    )
    .expect("valid sample window JSON")
}

#[laravel::test]
async fn authenticated_biometrics_window_writes_user_id_and_sanitized_fields_to_clickhouse(
    app: Application,
) -> laravel::Result<()> {
    let http = client::fake();
    let user = create!(User {
        name: "Taylor",
        email: "taylor@laravel.com",
        password: "secret"
    })
    .await?;

    app.post("/telemetry/biometrics")
        .acting_as(&user)
        .json(sample_window())
        .await
        .assert_no_content();

    http.assert_sent_count(1);
    let [(request, _)] = http.recorded().try_into().expect("one ClickHouse request");
    let row: serde_json::Value = serde_json::from_slice(request.body())?;

    assert_eq!(row["user_id"], user.id);
    assert_eq!(row["is_authenticated"], 1);
    assert_eq!(row["page_path"], "/dashboard/home");
    assert_eq!(row["pointer_type"], "mouse");
    assert_eq!(
        row["action_sequence"],
        json!(["move", "click", "focus", "type", "scroll"])
    );
    Ok(())
}

#[laravel::test]
async fn guest_biometrics_window_records_null_user_id(app: Application) -> laravel::Result<()> {
    let http = client::fake();

    app.post("/telemetry/biometrics")
        .json(sample_window())
        .await
        .assert_no_content();

    http.assert_sent_count(1);
    let [(request, _)] = http.recorded().try_into().expect("one ClickHouse request");
    let row: serde_json::Value = serde_json::from_slice(request.body())?;

    assert!(row["user_id"].is_null());
    assert_eq!(row["is_authenticated"], 0);
    Ok(())
}

#[laravel::test]
async fn invalid_biometrics_payload_is_rejected_without_calling_clickhouse(app: Application) {
    let http = client::fake();

    app.post("/telemetry/biometrics")
        .json(json!({ "session_id": "", "local_hour": 99 }))
        .await
        .assert_unprocessable();

    http.assert_nothing_sent();
}

#[laravel::test]
async fn clickhouse_failure_does_not_break_the_telemetry_endpoint(app: Application) {
    let http = client::fake().with("*", client::failed_connection());

    app.post("/telemetry/biometrics")
        .json(sample_window())
        .await
        .assert_no_content();

    http.assert_sent_count(1);
}
