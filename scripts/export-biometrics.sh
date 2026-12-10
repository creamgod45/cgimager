#!/usr/bin/env bash
# Export ClickHouse behavioral_windows into Parquet or CSV for Google Colab ML research.
#
# Usage:
#   scripts/export-biometrics.sh [parquet|csv] [output_path]
#
# Examples:
#   scripts/export-biometrics.sh
#   scripts/export-biometrics.sh csv storage/app/biometrics.csv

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

OUT="${2:-storage/app/biometrics.${EXT}}"
mkdir -p "$(dirname "$OUT")"

DB="${CLICKHOUSE_DATABASE:-biometrics}"
USER="${CLICKHOUSE_USER:-biometrics}"
PASS="${CLICKHOUSE_PASSWORD:-biometrics}"

docker exec cgwebframework-clickhouse \
    clickhouse-client \
    --user "$USER" \
    --password "$PASS" \
    --database "$DB" \
    --query "SELECT * FROM behavioral_windows ORDER BY recorded_at ASC FORMAT ${CH_FORMAT}" \
    > "$OUT"

ROWS=$(docker exec cgwebframework-clickhouse \
    clickhouse-client \
    --user "$USER" \
    --password "$PASS" \
    --database "$DB" \
    --query "SELECT count() FROM behavioral_windows")

echo "Exported ${ROWS} rows to ${OUT} (${CH_FORMAT})"
