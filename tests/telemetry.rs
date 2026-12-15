use app::models::User;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

fn sample_window_v1() -> serde_json::Value {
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
    .expect("valid v1 sample window JSON")
}

fn sample_window_v2() -> serde_json::Value {
    let mut value = sample_window_v1();
    let obj = value.as_object_mut().expect("object");
    obj.insert("actor_label".into(), json!("ai_playwright"));
    obj.insert("webdriver_flag".into(), json!(1));
    obj.insert("untrusted_event_ratio".into(), json!(0.15));
    obj.insert("zero_move_click_ratio".into(), json!(0.75));
    obj.insert("synthetic_input_ratio".into(), json!(0.5));
    obj.insert("zero_pressure_click_ratio".into(), json!(1.0));
    obj.insert("languages_count".into(), json!(2));
    obj.insert("plugins_count".into(), json!(0));
    obj.insert("hardware_concurrency".into(), json!(8));
    obj.insert("max_touch_points".into(), json!(0));
    obj.insert("pointer_fine_match".into(), json!(1));
    obj.insert("kdkd_median".into(), json!(165.5));
    obj.insert("kdkd_iqr".into(), json!(42.0));
    obj.insert("kdkd_p90".into(), json!(260.0));
    obj.insert("key_overlap_ratio".into(), json!(0.25));
    obj.insert("space_dwell_median".into(), json!(96.0));
    obj.insert("enter_dwell_median".into(), json!(112.0));
    obj.insert("backspace_dwell_median".into(), json!(78.0));
    obj.insert("backspace_flight_median".into(), json!(135.0));
    obj.insert("pointer_jerk_mean".into(), json!(0.002));
    obj.insert("pointer_micro_jitter_ratio".into(), json!(0.18));
    obj.insert("approach_decel_ratio".into(), json!(0.64));
    obj.insert("action_deltas_ms".into(), json!([0, 420, 180, 310, 999, 650]));
    obj.insert("type_to_move_median".into(), json!(480.0));
    obj.insert(
        "trajectories".into(),
        json!([
            {
                "trigger_kind": "click",
                "pointer_type": "mouse",
                "duration_ms": 96,
                "dx": [12.0, 18.0, 9.0, 3.0, 1.0],
                "dy": [4.0, 6.0, 3.0, 1.0, 0.5],
                "dt_ms": [16, 16, 16, 24, 24],
                "speed": [0.79, 1.18, 0.59, 0.13, 0.05]
            },
            {
                "trigger_kind": "invalid_kind",
                "pointer_type": "touch",
                "duration_ms": 64,
                "dx": [5.0, 4.0, 3.0, 2.0],
                "dy": [1.0, 1.0, 1.0, 1.0],
                "dt_ms": [16, 16, 16, 16],
                "speed": [0.32, 0.26, 0.20, 0.14]
            },
            {
                "trigger_kind": "click",
                "pointer_type": "mouse",
                "duration_ms": 32,
                "dx": [1.0, 2.0],
                "dy": [1.0, 2.0],
                "dt_ms": [16, 16],
                "speed": [0.1, 0.2]
            }
        ]),
    );
    obj.insert(
        "keystroke_sequences".into(),
        json!([
            {
                "duration_ms": 620,
                "dwell_ms": [82, 95, 76, 108, 88],
                "kdkd_ms": [0, 145, 118, 162, 107],
                "overlap": [0, 1, 0, 2, 0],
                "key_zone": ["left", "right", "space", "backspace", "secret_char"]
            },
            {
                "duration_ms": 150,
                "dwell_ms": [80, 90],
                "kdkd_ms": [0, 70],
                "overlap": [0, 0],
                "key_zone": ["left", "right"]
            }
        ]),
    );
    value
}

#[laravel::test]
async fn authenticated_biometrics_window_v2_writes_window_and_trajectories(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let user = create!(User {
        name: "Taylor",
        email: "taylor@laravel.com",
        password: "secret"
    })
    .await?;

    app.post("/telemetry/biometrics")
        .acting_as(&user)
        .json(sample_window_v2())
        .await
        .assert_no_content();

    http.assert_sent_count(3);
    let [(window_req, _), (traj_req, _), (key_req, _)] = http
        .recorded()
        .try_into()
        .expect("window + trajectory + keystroke sequence requests");

    let window_row: serde_json::Value = serde_json::from_slice(window_req.body())?;
    assert_eq!(window_row["user_id"], user.id);
    assert_eq!(window_row["is_authenticated"], 1);
    assert_eq!(window_row["actor_label"], "ai_playwright");
    assert_eq!(window_row["webdriver_flag"], 1);
    assert_eq!(window_row["zero_move_click_ratio"], 0.75);
    assert_eq!(window_row["synthetic_input_ratio"], 0.5);
    assert_eq!(window_row["page_path"], "/dashboard/home");
    assert_eq!(window_row["kdkd_median"], 165.5);
    assert_eq!(window_row["key_overlap_ratio"], 0.25);
    assert_eq!(window_row["approach_decel_ratio"], 0.64);
    assert_eq!(window_row["type_to_move_median"], 480.0);
    assert_eq!(
        window_row["action_sequence"],
        json!(["move", "click", "focus", "type", "scroll"])
    );
    assert_eq!(window_row["action_deltas_ms"], json!([0, 420, 180, 310, 650]));

    let traj_body = std::str::from_utf8(traj_req.body())?;
    let traj_rows: Vec<serde_json::Value> = traj_body
        .lines()
        .filter(|line| !line.is_empty())
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;
    assert_eq!(traj_rows.len(), 2, "short <4-point trajectory should be dropped");
    assert_eq!(traj_rows[0]["user_id"], user.id);
    assert_eq!(traj_rows[0]["actor_label"], "ai_playwright");
    assert_eq!(traj_rows[0]["trigger_kind"], "click");
    assert_eq!(traj_rows[0]["point_count"], 5);
    assert_eq!(traj_rows[1]["trigger_kind"], "burst");
    assert_eq!(traj_rows[1]["pointer_type"], "touch");
    assert_eq!(traj_rows[1]["point_count"], 4);

    let key_body = std::str::from_utf8(key_req.body())?;
    let key_rows: Vec<serde_json::Value> = key_body
        .lines()
        .filter(|line| !line.is_empty())
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;
    assert_eq!(key_rows.len(), 1, "short <4-key burst should be dropped");
    assert_eq!(key_rows[0]["user_id"], user.id);
    assert_eq!(key_rows[0]["actor_label"], "ai_playwright");
    assert_eq!(key_rows[0]["key_count"], 5);
    assert_eq!(key_rows[0]["overlap"], json!([0, 1, 0, 1, 0]));
    assert_eq!(
        key_rows[0]["key_zone"],
        json!(["left", "right", "space", "backspace", "other"])
    );
    Ok(())
}

#[laravel::test]
async fn guest_v1_payload_remains_backward_compatible(app: Application) -> laravel::Result<()> {
    let http = client::fake();

    app.post("/telemetry/biometrics")
        .json(sample_window_v1())
        .await
        .assert_no_content();

    http.assert_sent_count(1);
    let [(request, _)] = http.recorded().try_into().expect("one ClickHouse request");
    let row: serde_json::Value = serde_json::from_slice(request.body())?;

    assert!(row["user_id"].is_null());
    assert_eq!(row["is_authenticated"], 0);
    assert_eq!(row["actor_label"], "human");
    assert_eq!(row["webdriver_flag"], 0);
    assert_eq!(row["kdkd_median"], 0.0);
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
        .json(sample_window_v1())
        .await
        .assert_no_content();

    http.assert_sent_count(1);
}
