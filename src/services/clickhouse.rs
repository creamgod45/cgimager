use laravel::http::client;
use laravel::prelude::*;
use serde::Serialize;

use crate::config::services::ClickHouse;

#[derive(Debug, Clone, Serialize)]
pub struct BehavioralWindow {
    pub recorded_at: String,
    pub user_id: Option<i64>,
    pub is_authenticated: u8,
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
    pub pointer_samples: u16,
    pub pointer_speed_median: f32,
    pub pointer_speed_iqr: f32,
    pub pointer_speed_p90: f32,
    pub pointer_accel_mean: f32,
    pub pointer_accel_std: f32,
    pub pointer_curvature_mean: f32,
    pub pointer_straightness: f32,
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
}

pub async fn insert_window(config: &ClickHouse, row: &BehavioralWindow) -> laravel::Result<()> {
    if !config.enabled {
        return Ok(());
    }

    let endpoint = format!("{}/", config.url.trim_end_matches('/'));
    let payload = format!("{}\n", serde_json::to_string(row)?);

    let response = client::post(&endpoint)
        .basic_auth(&config.user, &config.password)
        .query([
            ("database", config.database.as_str()),
            ("query", "INSERT INTO behavioral_windows FORMAT JSONEachRow"),
        ])
        .timeout(2.seconds())
        .body(payload, "application/x-ndjson")
        .await?;

    if !response.successful() {
        return Err(laravel::Error::msg(format!(
            "ClickHouse insert failed ({}): {}",
            response.status(),
            response.text()
        )));
    }

    Ok(())
}
