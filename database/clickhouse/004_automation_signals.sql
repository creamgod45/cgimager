-- Idempotent v4 upgrade: adds actor_label (human vs AI/Playwright/CDP experimental label)
-- and passive browser automation / event authenticity signals without modifying historical rows.

ALTER TABLE biometrics.behavioral_windows
    ADD COLUMN IF NOT EXISTS actor_label LowCardinality(String) DEFAULT 'human' AFTER is_authenticated,
    ADD COLUMN IF NOT EXISTS webdriver_flag UInt8 DEFAULT 0 AFTER type_to_move_median,
    ADD COLUMN IF NOT EXISTS untrusted_event_ratio Float32 DEFAULT 0 AFTER webdriver_flag,
    ADD COLUMN IF NOT EXISTS zero_move_click_ratio Float32 DEFAULT 0 AFTER untrusted_event_ratio,
    ADD COLUMN IF NOT EXISTS synthetic_input_ratio Float32 DEFAULT 0 AFTER zero_move_click_ratio,
    ADD COLUMN IF NOT EXISTS zero_pressure_click_ratio Float32 DEFAULT 0 AFTER synthetic_input_ratio,
    ADD COLUMN IF NOT EXISTS languages_count UInt8 DEFAULT 0 AFTER zero_pressure_click_ratio,
    ADD COLUMN IF NOT EXISTS plugins_count UInt8 DEFAULT 0 AFTER languages_count,
    ADD COLUMN IF NOT EXISTS hardware_concurrency UInt8 DEFAULT 0 AFTER plugins_count,
    ADD COLUMN IF NOT EXISTS max_touch_points UInt8 DEFAULT 0 AFTER hardware_concurrency,
    ADD COLUMN IF NOT EXISTS pointer_fine_match UInt8 DEFAULT 0 AFTER max_touch_points;

ALTER TABLE biometrics.behavioral_trajectories
    ADD COLUMN IF NOT EXISTS actor_label LowCardinality(String) DEFAULT 'human' AFTER is_authenticated;

ALTER TABLE biometrics.behavioral_keystroke_sequences
    ADD COLUMN IF NOT EXISTS actor_label LowCardinality(String) DEFAULT 'human' AFTER is_authenticated;
