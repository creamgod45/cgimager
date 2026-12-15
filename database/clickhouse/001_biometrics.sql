CREATE DATABASE IF NOT EXISTS biometrics;

CREATE TABLE IF NOT EXISTS biometrics.behavioral_windows
(
    recorded_at                DateTime64(3, 'UTC'),
    user_id                    Nullable(Int64),
    is_authenticated           UInt8,
    session_id                 String,
    page_path                  LowCardinality(String),
    local_hour                 UInt8,
    local_dow                  UInt8,
    tz_offset_min              Int16,
    window_ms                  UInt32,
    viewport_w                 UInt16,
    viewport_h                 UInt16,
    dpr                        Float32,
    pointer_type               LowCardinality(String),

    -- Keystroke dynamics (timing & editing style only; never raw characters)
    key_count                  UInt16,
    backspace_ratio            Float32,
    dwell_median               Float32,
    dwell_iqr                  Float32,
    dwell_mean                 Float32,
    dwell_std                  Float32,
    flight_median              Float32,
    flight_iqr                 Float32,
    flight_mean                Float32,
    flight_std                 Float32,
    digraph_p90                Float32,
    paste_count                UInt16,
    kdkd_median                Float32 DEFAULT 0,
    kdkd_iqr                   Float32 DEFAULT 0,
    kdkd_p90                   Float32 DEFAULT 0,
    key_overlap_ratio          Float32 DEFAULT 0,
    space_dwell_median         Float32 DEFAULT 0,
    enter_dwell_median         Float32 DEFAULT 0,
    backspace_dwell_median     Float32 DEFAULT 0,
    backspace_flight_median    Float32 DEFAULT 0,

    -- Pointer / mouse / touch dynamics
    pointer_samples            UInt16,
    pointer_speed_median       Float32,
    pointer_speed_iqr          Float32,
    pointer_speed_p90          Float32,
    pointer_accel_mean         Float32,
    pointer_accel_std          Float32,
    pointer_curvature_mean     Float32,
    pointer_straightness       Float32,
    pointer_jerk_mean          Float32 DEFAULT 0,
    pointer_micro_jitter_ratio Float32 DEFAULT 0,
    approach_decel_ratio       Float32 DEFAULT 0,
    click_count                UInt16,
    click_hold_median          Float32,
    click_hold_iqr             Float32,
    click_hesitation_median    Float32,

    -- Scroll dynamics
    scroll_count               UInt16,
    scroll_speed_median        Float32,
    scroll_speed_iqr           Float32,
    scroll_dir_changes         UInt16,

    -- Reaction & navigation rhythm
    first_action_ms            Nullable(UInt32),
    focus_switches             UInt16,
    tab_nav_ratio              Float32,
    idle_ratio                 Float32,
    action_sequence            Array(LowCardinality(String)),
    action_deltas_ms           Array(UInt32) DEFAULT [],
    type_to_move_median        Float32 DEFAULT 0
)
ENGINE = MergeTree
PARTITION BY toYYYYMM(recorded_at)
ORDER BY (is_authenticated, session_id, recorded_at)
SETTINGS index_granularity = 8192;
