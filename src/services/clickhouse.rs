use laravel::http::client;
use laravel::prelude::*;
use serde::Serialize;

use crate::config::services::ClickHouse;

#[derive(Debug, Clone, Serialize)]
pub struct BehavioralWindow {
    pub recorded_at: String,
    pub user_id: Option<i64>,
    pub is_authenticated: u8,
    pub actor_label: String,
    pub session_id: String,
    pub page_path: String,
    pub local_hour: u8,
    pub local_dow: u8,
    pub tz_offset_min: i16,
    pub window_ms: u32,
    pub viewport_w: u16,
    pub viewport_h: u16,
    pub dpr: f32,
    pub pointer_type: String,
    pub key_count: u16,
    pub backspace_ratio: f32,
    pub dwell_median: f32,
    pub dwell_iqr: f32,
    pub dwell_mean: f32,
    pub dwell_std: f32,
    pub flight_median: f32,
    pub flight_iqr: f32,
    pub flight_mean: f32,
    pub flight_std: f32,
    pub digraph_p90: f32,
    pub paste_count: u16,
    pub kdkd_median: f32,
    pub kdkd_iqr: f32,
    pub kdkd_p90: f32,
    pub key_overlap_ratio: f32,
    pub space_dwell_median: f32,
    pub enter_dwell_median: f32,
    pub backspace_dwell_median: f32,
    pub backspace_flight_median: f32,
    pub pointer_samples: u16,
    pub pointer_speed_median: f32,
    pub pointer_speed_iqr: f32,
    pub pointer_speed_p90: f32,
    pub pointer_accel_mean: f32,
    pub pointer_accel_std: f32,
    pub pointer_curvature_mean: f32,
    pub pointer_straightness: f32,
    pub pointer_jerk_mean: f32,
    pub pointer_micro_jitter_ratio: f32,
    pub approach_decel_ratio: f32,
    pub click_count: u16,
    pub click_hold_median: f32,
    pub click_hold_iqr: f32,
    pub click_hesitation_median: f32,
    pub scroll_count: u16,
    pub scroll_speed_median: f32,
    pub scroll_speed_iqr: f32,
    pub scroll_dir_changes: u16,
    pub first_action_ms: Option<u32>,
    pub focus_switches: u16,
    pub tab_nav_ratio: f32,
    pub idle_ratio: f32,
    pub action_sequence: Vec<String>,
    pub action_deltas_ms: Vec<u32>,
    pub type_to_move_median: f32,
    pub webdriver_flag: u8,
    pub untrusted_event_ratio: f32,
    pub zero_move_click_ratio: f32,
    pub synthetic_input_ratio: f32,
    pub zero_pressure_click_ratio: f32,
    pub languages_count: u8,
    pub plugins_count: u8,
    pub hardware_concurrency: u8,
    pub max_touch_points: u8,
    pub pointer_fine_match: u8,
}

#[derive(Debug, Clone, Serialize)]
pub struct BehavioralTrajectory {
    pub recorded_at: String,
    pub user_id: Option<i64>,
    pub is_authenticated: u8,
    pub actor_label: String,
    pub session_id: String,
    pub page_path: String,
    pub trigger_kind: String,
    pub pointer_type: String,
    pub viewport_w: u16,
    pub viewport_h: u16,
    pub dpr: f32,
    pub point_count: u16,
    pub duration_ms: u32,
    pub dx: Vec<f32>,
    pub dy: Vec<f32>,
    pub dt_ms: Vec<u16>,
    pub speed: Vec<f32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BehavioralKeystrokeSequence {
    pub recorded_at: String,
    pub user_id: Option<i64>,
    pub is_authenticated: u8,
    pub actor_label: String,
    pub session_id: String,
    pub page_path: String,
    pub key_count: u16,
    pub duration_ms: u32,
    pub dwell_ms: Vec<u16>,
    pub kdkd_ms: Vec<u16>,
    pub overlap: Vec<u8>,
    pub key_zone: Vec<String>,
}

pub async fn insert_window(config: &ClickHouse, row: &BehavioralWindow) -> laravel::Result<()> {
    insert_json_rows(config, "behavioral_windows", std::slice::from_ref(row)).await
}

pub async fn insert_trajectories(config: &ClickHouse, rows: &[BehavioralTrajectory]) -> laravel::Result<()> {
    if rows.is_empty() {
        return Ok(());
    }
    insert_json_rows(config, "behavioral_trajectories", rows).await
}

pub async fn insert_keystroke_sequences(
    config: &ClickHouse,
    rows: &[BehavioralKeystrokeSequence],
) -> laravel::Result<()> {
    if rows.is_empty() {
        return Ok(());
    }
    insert_json_rows(config, "behavioral_keystroke_sequences", rows).await
}

async fn insert_json_rows<T: Serialize>(config: &ClickHouse, table: &str, rows: &[T]) -> laravel::Result<()> {
    if !config.enabled || rows.is_empty() {
        return Ok(());
    }

    let endpoint = format!("{}/", config.url.trim_end_matches('/'));
    let mut payload = String::new();
    for row in rows {
        payload.push_str(&serde_json::to_string(row)?);
        payload.push('\n');
    }

    let query = format!("INSERT INTO {table} FORMAT JSONEachRow");
    let response = client::post(&endpoint)
        .basic_auth(&config.user, &config.password)
        .query([("database", config.database.as_str()), ("query", query.as_str())])
        .timeout(2.seconds())
        .body(payload, "application/x-ndjson")
        .await?;

    if !response.successful() {
        return Err(laravel::Error::msg(format!(
            "ClickHouse insert into {table} failed ({}): {}",
            response.status(),
            response.text()
        )));
    }

    Ok(())
}
