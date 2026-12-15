-- De-identified keystroke timing sequences for multimodal LSTM/GRU/Transformer models.
-- Stores only coarse physical key zones (left/right/space/enter/backspace/other) and timing;
-- never records actual characters or password fields.

CREATE TABLE IF NOT EXISTS biometrics.behavioral_keystroke_sequences
(
    recorded_at      DateTime64(3, 'UTC'),
    user_id          Nullable(Int64),
    is_authenticated UInt8,
    session_id       String,
    page_path        LowCardinality(String),
    key_count        UInt16,
    duration_ms      UInt32,
    dwell_ms         Array(UInt16),
    kdkd_ms          Array(UInt16),
    overlap          Array(UInt8),
    key_zone         Array(LowCardinality(String))
)
ENGINE = MergeTree
PARTITION BY toYYYYMM(recorded_at)
ORDER BY (is_authenticated, session_id, recorded_at)
SETTINGS index_granularity = 8192;
