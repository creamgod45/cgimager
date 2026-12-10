use laravel::auth::Auth;
use laravel::config::Section;
use laravel::http::StatusCode;
use laravel::prelude::*;

use crate::config::services::ClickHouse;
use crate::models::User;
use crate::services::clickhouse::{self, BehavioralWindow};

const ALLOWED_ACTIONS: &[&str] = &["move", "click", "focus", "type", "scroll", "paste"];
const ALLOWED_POINTER_TYPES: &[&str] = &["mouse", "touch", "pen", "unknown"];
const MAX_ACTION_SEQUENCE: usize = 64;

#[laravel::input]
#[validate(anyone)]
pub struct BiometricsWindowInput {
    #[validate(required, max_length(64))]
    pub session_id: String,
    #[validate(required, max_length(255))]
    pub page_path: String,
    #[validate(max_value(23))]
    pub local_hour: u8,
    #[validate(max_value(6))]
    pub local_dow: u8,
    #[validate(min_value(-840), max_value(840))]
    pub tz_offset_min: i16,
    #[validate(min_value(1), max_value(600_000))]
    pub window_ms: u32,
    pub viewport_w: u16,
    pub viewport_h: u16,
    pub dpr: f32,
    #[validate(max_length(16))]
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
    #[serde(default)]
    pub action_sequence: Vec<String>,
}

pub async fn store(
    auth: Auth<User>,
    clickhouse_config: Section<ClickHouse>,
    Valid(input): Valid<BiometricsWindowInput>,
) -> laravel::Result<StatusCode> {
    let user_id = auth.user().await?.map(|user| user.id);

    let pointer_type = if ALLOWED_POINTER_TYPES.contains(&input.pointer_type.as_str()) {
        input.pointer_type
    } else {
        "unknown".to_owned()
    };

    let page_path = input.page_path.split(['?', '#']).next().unwrap_or("/").to_owned();
    let action_sequence = input
        .action_sequence
        .into_iter()
        .filter(|action| ALLOWED_ACTIONS.contains(&action.as_str()))
        .take(MAX_ACTION_SEQUENCE)
        .collect();

    let row = BehavioralWindow {
        recorded_at: laravel::now().format("%Y-%m-%d %H:%M:%S%.3f"),
        user_id,
        is_authenticated: u8::from(user_id.is_some()),
        session_id: input.session_id,
        page_path,
        local_hour: input.local_hour,
        local_dow: input.local_dow,
        tz_offset_min: input.tz_offset_min,
        window_ms: input.window_ms,
        viewport_w: input.viewport_w,
        viewport_h: input.viewport_h,
        dpr: finite(input.dpr, 0.0, 10.0),
        pointer_type,
        key_count: input.key_count,
        backspace_ratio: finite(input.backspace_ratio, 0.0, 1.0),
        dwell_median: finite(input.dwell_median, 0.0, 10_000.0),
        dwell_iqr: finite(input.dwell_iqr, 0.0, 10_000.0),
        dwell_mean: finite(input.dwell_mean, 0.0, 10_000.0),
        dwell_std: finite(input.dwell_std, 0.0, 10_000.0),
        flight_median: finite(input.flight_median, 0.0, 30_000.0),
        flight_iqr: finite(input.flight_iqr, 0.0, 30_000.0),
        flight_mean: finite(input.flight_mean, 0.0, 30_000.0),
        flight_std: finite(input.flight_std, 0.0, 30_000.0),
        digraph_p90: finite(input.digraph_p90, 0.0, 30_000.0),
        paste_count: input.paste_count,
        pointer_samples: input.pointer_samples,
        pointer_speed_median: finite(input.pointer_speed_median, 0.0, 100.0),
        pointer_speed_iqr: finite(input.pointer_speed_iqr, 0.0, 100.0),
        pointer_speed_p90: finite(input.pointer_speed_p90, 0.0, 100.0),
        pointer_accel_mean: finite(input.pointer_accel_mean, 0.0, 100.0),
        pointer_accel_std: finite(input.pointer_accel_std, 0.0, 100.0),
        pointer_curvature_mean: finite(input.pointer_curvature_mean, 0.0, std::f32::consts::PI),
        pointer_straightness: finite(input.pointer_straightness, 0.0, 1.0),
        click_count: input.click_count,
        click_hold_median: finite(input.click_hold_median, 0.0, 10_000.0),
        click_hold_iqr: finite(input.click_hold_iqr, 0.0, 10_000.0),
        click_hesitation_median: finite(input.click_hesitation_median, 0.0, 30_000.0),
        scroll_count: input.scroll_count,
        scroll_speed_median: finite(input.scroll_speed_median, 0.0, 100.0),
        scroll_speed_iqr: finite(input.scroll_speed_iqr, 0.0, 100.0),
        scroll_dir_changes: input.scroll_dir_changes,
        first_action_ms: input.first_action_ms.map(|ms| ms.min(600_000)),
        focus_switches: input.focus_switches,
        tab_nav_ratio: finite(input.tab_nav_ratio, 0.0, 1.0),
        idle_ratio: finite(input.idle_ratio, 0.0, 1.0),
        action_sequence,
    };

    // Telemetry must never degrade page UX if ClickHouse is temporarily unreachable...
    if let Err(error) = clickhouse::insert_window(&clickhouse_config, &row).await {
        tracing::warn!(%error, "failed to write behavioral biometrics window to ClickHouse");
    }

    Ok(StatusCode::NO_CONTENT)
}

fn finite(value: f32, min: f32, max: f32) -> f32 {
    if value.is_finite() { value.clamp(min, max) } else { 0.0 }
}
