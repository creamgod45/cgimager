#!/usr/bin/env bash
# Export ClickHouse behavioral_windows and behavioral_trajectories into Parquet or CSV
# for Google Colab ML research.
#
# Usage:
#   scripts/export-biometrics.sh [parquet|csv] [output_dir]
#
# Examples:
#   scripts/export-biometrics.sh
#   scripts/export-biometrics.sh csv storage/app

set -euo pipefail

FORMAT_ARG="${1:-parquet}"
case "$FORMAT_ARG" in
    parquet|Parquet)
        CH_FORMAT="Parquet"
        EXT="parquet"
        ;;
    csv|CSV)
        CH_FORMAT="CSVWithNames"
        EXT="csv"
        ;;
    *)
        echo "Unsupported format: $FORMAT_ARG (use parquet or csv)" >&2
        exit 2
        ;;
esac

OUT_DIR="${2:-storage/app}"
mkdir -p "$OUT_DIR"

DB="${CLICKHOUSE_DATABASE:-biometrics}"
USER="${CLICKHOUSE_USER:-biometrics}"
PASS="${CLICKHOUSE_PASSWORD:-biometrics}"

export_table() {
    local table="$1"
    local filename="$2"
    local target="${OUT_DIR}/${filename}.${EXT}"

    docker exec cgwebframework-clickhouse \
        clickhouse-client \
        --user "$USER" \
        --password "$PASS" \
        --database "$DB" \
        --query "SELECT * FROM ${table} ORDER BY recorded_at ASC FORMAT ${CH_FORMAT}" \
        > "$target"

    local rows
    rows=$(docker exec cgwebframework-clickhouse \
        clickhouse-client \
        --user "$USER" \
        --password "$PASS" \
        --database "$DB" \
        --query "SELECT count() FROM ${table}")

    echo "Exported ${rows} rows from ${table} -> ${target} (${CH_FORMAT})"
}

export_table "behavioral_windows" "biometrics_windows"
export_table "behavioral_trajectories" "biometrics_trajectories"
export_table "behavioral_keystroke_sequences" "biometrics_keystrokes"
