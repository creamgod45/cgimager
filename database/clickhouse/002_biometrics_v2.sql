-- Idempotent v2 upgrade: adds micro-biometric columns to existing behavioral_windows
-- without touching historical rows, and creates behavioral_trajectories for LSTM/GRU models.

ALTER TABLE biometrics.behavioral_windows
    ADD COLUMN IF NOT EXISTS kdkd_median Float32 DEFAULT 0 AFTER paste_count,
    ADD COLUMN IF NOT EXISTS kdkd_iqr Float32 DEFAULT 0 AFTER kdkd_median,
    ADD COLUMN IF NOT EXISTS kdkd_p90 Float32 DEFAULT 0 AFTER kdkd_iqr,
    ADD COLUMN IF NOT EXISTS key_overlap_ratio Float32 DEFAULT 0 AFTER kdkd_p90,
    ADD COLUMN IF NOT EXISTS space_dwell_median Float32 DEFAULT 0 AFTER key_overlap_ratio,
    ADD COLUMN IF NOT EXISTS enter_dwell_median Float32 DEFAULT 0 AFTER space_dwell_median,
    ADD COLUMN IF NOT EXISTS backspace_dwell_median Float32 DEFAULT 0 AFTER enter_dwell_median,
    ADD COLUMN IF NOT EXISTS backspace_flight_median Float32 DEFAULT 0 AFTER backspace_dwell_median,
    ADD COLUMN IF NOT EXISTS pointer_jerk_mean Float32 DEFAULT 0 AFTER pointer_straightness,
    ADD COLUMN IF NOT EXISTS pointer_micro_jitter_ratio Float32 DEFAULT 0 AFTER pointer_jerk_mean,
    ADD COLUMN IF NOT EXISTS approach_decel_ratio Float32 DEFAULT 0 AFTER pointer_micro_jitter_ratio,
    ADD COLUMN IF NOT EXISTS action_deltas_ms Array(UInt32) DEFAULT [] AFTER action_sequence,
    ADD COLUMN IF NOT EXISTS type_to_move_median Float32 DEFAULT 0 AFTER action_deltas_ms;

CREATE TABLE IF NOT EXISTS biometrics.behavioral_trajectories
(
    recorded_at      DateTime64(3, 'UTC'),
    user_id          Nullable(Int64),
    is_authenticated UInt8,
    session_id       String,
    page_path        LowCardinality(String),
    trigger_kind     LowCardinality(String),
    pointer_type     LowCardinality(String),
    viewport_w       UInt16,
    viewport_h       UInt16,
    dpr              Float32,
    point_count      UInt16,
    duration_ms      UInt32,
    dx               Array(Float32),
    dy               Array(Float32),
    dt_ms            Array(UInt16),
    speed            Array(Float32)
)
ENGINE = MergeTree
PARTITION BY toYYYYMM(recorded_at)
ORDER BY (is_authenticated, session_id, recorded_at)
SETTINGS index_granularity = 8192;
