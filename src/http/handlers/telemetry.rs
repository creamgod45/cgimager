use laravel::auth::Auth;
use laravel::config::Section;
use laravel::http::StatusCode;
use laravel::prelude::*;

use crate::config::services::ClickHouse;
use crate::models::User;
use crate::services::clickhouse::{self, BehavioralKeystrokeSequence, BehavioralTrajectory, BehavioralWindow};

const ALLOWED_ACTIONS: &[&str] = &["move", "click", "focus", "type", "scroll", "paste"];
const ALLOWED_ACTOR_LABELS: &[&str] = &["human", "ai_playwright", "ai_cdp", "ai_browser", "bot_script"];
const ALLOWED_POINTER_TYPES: &[&str] = &["mouse", "touch", "pen", "unknown"];
const ALLOWED_TRIGGER_KINDS: &[&str] = &["click", "drag", "burst"];
const ALLOWED_KEY_ZONES: &[&str] = &["left", "right", "space", "enter", "backspace", "other"];
const MAX_ACTION_SEQUENCE: usize = 64;
const MAX_TRAJECTORIES: usize = 16;
const MIN_TRAJECTORY_POINTS: usize = 4;
const MAX_TRAJECTORY_POINTS: usize = 128;
const MAX_KEYSTROKE_SEQUENCES: usize = 8;
const MIN_KEYSTROKE_EVENTS: usize = 4;
const MAX_KEYSTROKE_EVENTS: usize = 128;

#[laravel::input]
#[derive(Debug)]
pub struct KeystrokeSequenceInput {
    #[serde(default)]
    pub duration_ms: u32,
    #[serde(default)]
    pub dwell_ms: Vec<u16>,
    #[serde(default)]
    pub kdkd_ms: Vec<u16>,
    #[serde(default)]
    pub overlap: Vec<u8>,
    #[serde(default)]
    pub key_zone: Vec<String>,
}

#[laravel::input]
#[derive(Debug)]
pub struct TrajectoryInput {
    #[serde(default)]
    pub trigger_kind: String,
    #[serde(default)]
    pub pointer_type: String,
    #[serde(default)]
    pub duration_ms: u32,
    #[serde(default)]
    pub dx: Vec<f32>,
    #[serde(default)]
    pub dy: Vec<f32>,
    #[serde(default)]
    pub dt_ms: Vec<u16>,
    #[serde(default)]
    pub speed: Vec<f32>,
}

#[laravel::input]
#[validate(anyone)]
pub struct BiometricsWindowInput {
    #[serde(default)]
    #[validate(max_length(32))]
    pub actor_label: String,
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
    #[serde(default)]
    pub kdkd_median: f32,
    #[serde(default)]
    pub kdkd_iqr: f32,
    #[serde(default)]
    pub kdkd_p90: f32,
    #[serde(default)]
    pub key_overlap_ratio: f32,
    #[serde(default)]
    pub space_dwell_median: f32,
    #[serde(default)]
    pub enter_dwell_median: f32,
    #[serde(default)]
    pub backspace_dwell_median: f32,
    #[serde(default)]
    pub backspace_flight_median: f32,

    pub pointer_samples: u16,
    pub pointer_speed_median: f32,
    pub pointer_speed_iqr: f32,
    pub pointer_speed_p90: f32,
    pub pointer_accel_mean: f32,
    pub pointer_accel_std: f32,
    pub pointer_curvature_mean: f32,
    pub pointer_straightness: f32,
    #[serde(default)]
    pub pointer_jerk_mean: f32,
    #[serde(default)]
    pub pointer_micro_jitter_ratio: f32,
    #[serde(default)]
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
    #[serde(default)]
    pub action_sequence: Vec<String>,
    #[serde(default)]
    pub action_deltas_ms: Vec<u32>,
    #[serde(default)]
    pub type_to_move_median: f32,
    #[serde(default)]
    pub webdriver_flag: u8,
    #[serde(default)]
    pub untrusted_event_ratio: f32,
    #[serde(default)]
    pub zero_move_click_ratio: f32,
    #[serde(default)]
    pub synthetic_input_ratio: f32,
    #[serde(default)]
    pub zero_pressure_click_ratio: f32,
    #[serde(default)]
    pub languages_count: u8,
    #[serde(default)]
    pub plugins_count: u8,
    #[serde(default)]
    pub hardware_concurrency: u8,
    #[serde(default)]
    pub max_touch_points: u8,
    #[serde(default)]
    pub pointer_fine_match: u8,
    #[serde(default)]
    pub trajectories: Vec<TrajectoryInput>,
    #[serde(default)]
    pub keystroke_sequences: Vec<KeystrokeSequenceInput>,
}

pub async fn store(
    auth: Auth<User>,
    clickhouse_config: Section<ClickHouse>,
    Valid(input): Valid<BiometricsWindowInput>,
) -> laravel::Result<StatusCode> {
    let user_id = auth.user().await?.map(|user| user.id);
    let is_authenticated = u8::from(user_id.is_some());
    let actor_label = sanitize_actor_label(input.actor_label);
    let recorded_at = laravel::now().format("%Y-%m-%d %H:%M:%S%.3f");
    let pointer_type = sanitize_pointer_type(input.pointer_type);
    let page_path = input.page_path.split(['?', '#']).next().unwrap_or("/").to_owned();
    let dpr = finite(input.dpr, 0.0, 10.0);

    let (action_sequence, action_deltas_ms) = sanitize_actions(input.action_sequence, input.action_deltas_ms);

    let trajectories: Vec<BehavioralTrajectory> = input
        .trajectories
        .into_iter()
        .take(MAX_TRAJECTORIES)
        .filter_map(|raw| {
            sanitize_trajectory(
                raw,
                &recorded_at,
                user_id,
                is_authenticated,
                &actor_label,
                &input.session_id,
                &page_path,
                &pointer_type,
                input.viewport_w,
                input.viewport_h,
                dpr,
            )
        })
        .collect();

    let keystroke_sequences: Vec<BehavioralKeystrokeSequence> = input
        .keystroke_sequences
        .into_iter()
        .take(MAX_KEYSTROKE_SEQUENCES)
        .filter_map(|raw| {
            sanitize_keystroke_sequence(
                raw,
                &recorded_at,
                user_id,
                is_authenticated,
                &actor_label,
                &input.session_id,
                &page_path,
            )
        })
        .collect();

    let row = BehavioralWindow {
        recorded_at,
        user_id,
        is_authenticated,
        actor_label,
        session_id: input.session_id,
        page_path,
        local_hour: input.local_hour,
        local_dow: input.local_dow,
        tz_offset_min: input.tz_offset_min,
        window_ms: input.window_ms,
        viewport_w: input.viewport_w,
        viewport_h: input.viewport_h,
        dpr,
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
        kdkd_median: finite(input.kdkd_median, 0.0, 30_000.0),
        kdkd_iqr: finite(input.kdkd_iqr, 0.0, 30_000.0),
        kdkd_p90: finite(input.kdkd_p90, 0.0, 30_000.0),
        key_overlap_ratio: finite(input.key_overlap_ratio, 0.0, 1.0),
        space_dwell_median: finite(input.space_dwell_median, 0.0, 10_000.0),
        enter_dwell_median: finite(input.enter_dwell_median, 0.0, 10_000.0),
        backspace_dwell_median: finite(input.backspace_dwell_median, 0.0, 10_000.0),
        backspace_flight_median: finite(input.backspace_flight_median, 0.0, 30_000.0),
        pointer_samples: input.pointer_samples,
        pointer_speed_median: finite(input.pointer_speed_median, 0.0, 100.0),
        pointer_speed_iqr: finite(input.pointer_speed_iqr, 0.0, 100.0),
        pointer_speed_p90: finite(input.pointer_speed_p90, 0.0, 100.0),
        pointer_accel_mean: finite(input.pointer_accel_mean, 0.0, 100.0),
        pointer_accel_std: finite(input.pointer_accel_std, 0.0, 100.0),
        pointer_curvature_mean: finite(input.pointer_curvature_mean, 0.0, std::f32::consts::PI),
        pointer_straightness: finite(input.pointer_straightness, 0.0, 1.0),
        pointer_jerk_mean: finite(input.pointer_jerk_mean, 0.0, 100.0),
        pointer_micro_jitter_ratio: finite(input.pointer_micro_jitter_ratio, 0.0, 1.0),
        approach_decel_ratio: finite(input.approach_decel_ratio, 0.0, 20.0),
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
        action_deltas_ms,
        type_to_move_median: finite(input.type_to_move_median, 0.0, 30_000.0),
        webdriver_flag: u8::from(input.webdriver_flag != 0),
        untrusted_event_ratio: finite(input.untrusted_event_ratio, 0.0, 1.0),
        zero_move_click_ratio: finite(input.zero_move_click_ratio, 0.0, 1.0),
        synthetic_input_ratio: finite(input.synthetic_input_ratio, 0.0, 1.0),
        zero_pressure_click_ratio: finite(input.zero_pressure_click_ratio, 0.0, 1.0),
        languages_count: input.languages_count,
        plugins_count: input.plugins_count,
        hardware_concurrency: input.hardware_concurrency,
        max_touch_points: input.max_touch_points,
        pointer_fine_match: u8::from(input.pointer_fine_match != 0),
    };

    // Telemetry must never degrade page UX if ClickHouse is temporarily unreachable...
    if let Err(error) = clickhouse::insert_window(&clickhouse_config, &row).await {
        tracing::warn!(%error, "failed to write behavioral biometrics window to ClickHouse");
    }
    if let Err(error) = clickhouse::insert_trajectories(&clickhouse_config, &trajectories).await {
        tracing::warn!(%error, "failed to write behavioral trajectories to ClickHouse");
    }
    if let Err(error) = clickhouse::insert_keystroke_sequences(&clickhouse_config, &keystroke_sequences).await {
        tracing::warn!(%error, "failed to write behavioral keystroke sequences to ClickHouse");
    }

    Ok(StatusCode::NO_CONTENT)
}

fn sanitize_actor_label(value: String) -> String {
    let trimmed = value.trim().to_ascii_lowercase();
    if ALLOWED_ACTOR_LABELS.contains(&trimmed.as_str()) {
        trimmed
    } else {
        "human".to_owned()
    }
}

fn sanitize_pointer_type(value: String) -> String {
    if ALLOWED_POINTER_TYPES.contains(&value.as_str()) {
        value
    } else {
        "unknown".to_owned()
    }
}

fn sanitize_actions(actions: Vec<String>, deltas: Vec<u32>) -> (Vec<String>, Vec<u32>) {
    let mut out_actions = Vec::new();
    let mut out_deltas = Vec::new();
    for (index, action) in actions.into_iter().enumerate() {
        if out_actions.len() >= MAX_ACTION_SEQUENCE {
            break;
        }
        if ALLOWED_ACTIONS.contains(&action.as_str()) {
            out_actions.push(action);
            out_deltas.push(deltas.get(index).copied().unwrap_or(0).min(600_000));
        }
    }
    (out_actions, out_deltas)
}

#[allow(clippy::too_many_arguments)]
fn sanitize_trajectory(
    raw: TrajectoryInput,
    recorded_at: &str,
    user_id: Option<i64>,
    is_authenticated: u8,
    actor_label: &str,
    session_id: &str,
    page_path: &str,
    default_pointer_type: &str,
    viewport_w: u16,
    viewport_h: u16,
    dpr: f32,
) -> Option<BehavioralTrajectory> {
    let len = raw
        .dx
        .len()
        .min(raw.dy.len())
        .min(raw.dt_ms.len())
        .min(raw.speed.len())
        .min(MAX_TRAJECTORY_POINTS);
    if len < MIN_TRAJECTORY_POINTS {
        return None;
    }

    let trigger_kind = if ALLOWED_TRIGGER_KINDS.contains(&raw.trigger_kind.as_str()) {
        raw.trigger_kind
    } else {
        "burst".to_owned()
    };
    let pointer_type = if ALLOWED_POINTER_TYPES.contains(&raw.pointer_type.as_str()) {
        raw.pointer_type
    } else {
        default_pointer_type.to_owned()
    };

    let dx = raw
        .dx
        .into_iter()
        .take(len)
        .map(|v| finite(v, -10_000.0, 10_000.0))
        .collect();
    let dy = raw
        .dy
        .into_iter()
        .take(len)
        .map(|v| finite(v, -10_000.0, 10_000.0))
        .collect();
    let dt_ms = raw.dt_ms.into_iter().take(len).map(|ms| ms.min(5_000)).collect();
    let speed = raw.speed.into_iter().take(len).map(|v| finite(v, 0.0, 100.0)).collect();

    Some(BehavioralTrajectory {
        recorded_at: recorded_at.to_owned(),
        user_id,
        is_authenticated,
        actor_label: actor_label.to_owned(),
        session_id: session_id.to_owned(),
        page_path: page_path.to_owned(),
        trigger_kind,
        pointer_type,
        viewport_w,
        viewport_h,
        dpr,
        point_count: u16::try_from(len).unwrap_or(u16::MAX),
        duration_ms: raw.duration_ms.min(60_000),
        dx,
        dy,
        dt_ms,
        speed,
    })
}

fn sanitize_keystroke_sequence(
    raw: KeystrokeSequenceInput,
    recorded_at: &str,
    user_id: Option<i64>,
    is_authenticated: u8,
    actor_label: &str,
    session_id: &str,
    page_path: &str,
) -> Option<BehavioralKeystrokeSequence> {
    let len = raw
        .dwell_ms
        .len()
        .min(raw.kdkd_ms.len())
        .min(raw.overlap.len())
        .min(raw.key_zone.len())
        .min(MAX_KEYSTROKE_EVENTS);
    if len < MIN_KEYSTROKE_EVENTS {
        return None;
    }

    let dwell_ms = raw.dwell_ms.into_iter().take(len).map(|ms| ms.min(5_000)).collect();
    let kdkd_ms = raw.kdkd_ms.into_iter().take(len).map(|ms| ms.min(10_000)).collect();
    let overlap = raw.overlap.into_iter().take(len).map(|v| u8::from(v != 0)).collect();
    let key_zone = raw
        .key_zone
        .into_iter()
        .take(len)
        .map(|zone| {
            if ALLOWED_KEY_ZONES.contains(&zone.as_str()) {
                zone
            } else {
                "other".to_owned()
            }
        })
        .collect();

    Some(BehavioralKeystrokeSequence {
        recorded_at: recorded_at.to_owned(),
        user_id,
        is_authenticated,
        actor_label: actor_label.to_owned(),
        session_id: session_id.to_owned(),
        page_path: page_path.to_owned(),
        key_count: u16::try_from(len).unwrap_or(u16::MAX),
        duration_ms: raw.duration_ms.min(60_000),
        dwell_ms,
        kdkd_ms,
        overlap,
        key_zone,
    })
}

fn finite(value: f32, min: f32, max: f32) -> f32 {
    if value.is_finite() { value.clamp(min, max) } else { 0.0 }
}
