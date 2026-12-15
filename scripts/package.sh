#!/usr/bin/env bash
# Build a release and lay it out as a self-contained server directory.
#
#     scripts/package.sh [--skip-build] [OUTPUT_DIR]        (default: dist/server)
#
# What the server needs at runtime, and where it comes from:
#
#   server              target/release/cgimager (migrations, schema and
#                       resources/lang are compiled in)
#   resources/views/    read from disk on every render: mirrored, stale files removed
#   public/             Vite build output, images, favicon: mirrored, stale files removed
#                       (never `public/hot`: it would point pages at the Vite dev server)
#   storage/            uploads, logs, SQLite: created if missing, never overwritten
#   .env                kept as is; created from .env.example on the first run
#   compose-db.yaml     PostgreSQL (pg_jieba + pgvector), ClickHouse and MarkItDown, with the
#                       files it builds and mounts: database/postgres/, database/clickhouse/,
#                       docker/markitdown/ (mirrored); `docker compose -f compose-db.yaml`
#                       reads the database settings from the package's .env
#   compose-llm-*.yaml  Standard AI runtime stacks for NVIDIA CUDA and CPU-only hosts
#   scripts/            setup-llm.sh, setup-llm.ps1, run-deepseek-ocr.sh (mac/nvidia/cpu)
#
# --skip-build packages the current target/release and public/build without rebuilding.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD=1
OUT="./dist"

for argument in "$@"; do
    case "$argument" in
        --skip-build) BUILD=0 ;;
        -h | --help)
            sed -n '2,22p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        -*)
            echo "Unknown option: $argument" >&2
            exit 2
            ;;
        *) OUT="$argument" ;;
    esac
done

OUT="${OUT:-$ROOT/dist/server}"
case "$OUT" in
    /*) ;;
    *) OUT="$PWD/$OUT" ;;
esac
BIN_NAME="$(awk -F'"' '/^name[[:space:]]*=/ { print $2; exit }' "$ROOT/Cargo.toml")"
BINARY="$ROOT/target/release/${BIN_NAME:-cgimager}"

step() { printf '\n==> %s\n' "$1"; }

cd "$ROOT"

if [[ "$BUILD" == 1 ]]; then
    step "cargo build --release"
    cargo build --release

    step "npm run build"
    npm run build
fi

[[ -x "$BINARY" ]] || { echo "Missing $BINARY: run without --skip-build." >&2; exit 1; }
[[ -f public/build/manifest.json ]] || { echo "Missing public/build/manifest.json: run without --skip-build." >&2; exit 1; }

step "Packaging into $OUT"
mkdir -p "$OUT/resources" "$OUT/storage/app/public" "$OUT/storage/logs"

# 先複製成暫存檔再改名：正在執行的舊 server 不受影響，也不會留下寫到一半的執行檔
cp "$BINARY" "$OUT/server.tmp"
chmod 755 "$OUT/server.tmp"
mv -f "$OUT/server.tmp" "$OUT/server"

rsync -a --delete "$ROOT/resources/views/" "$OUT/resources/views/"
rsync -a --delete --exclude 'hot' --exclude 'storage' "$ROOT/public/" "$OUT/public/"
cp "$ROOT/compose-db.yaml" "$OUT/compose-db.yaml"
for compose_file in compose-llm-nvidia.yaml compose-llm-cpu.yaml compose-ocr.yaml; do
    if [[ -f "$ROOT/$compose_file" ]]; then
        cp "$ROOT/$compose_file" "$OUT/$compose_file"
    fi
done
mkdir -p "$OUT/scripts"
for helper in setup-llm.sh setup-llm.ps1 run-deepseek-ocr.sh; do
    if [[ -f "$ROOT/scripts/$helper" ]]; then
        cp "$ROOT/scripts/$helper" "$OUT/scripts/$helper"
    fi
done
chmod +x "$OUT/scripts/setup-llm.sh" "$OUT/scripts/run-deepseek-ocr.sh" 2>/dev/null || true
for service in database/postgres database/clickhouse docker/markitdown; do
    mkdir -p "$OUT/$service"
    rsync -a --delete --exclude '.DS_Store' "$ROOT/$service/" "$OUT/$service/"
done
if [[ -d "$ROOT/deploy/systemd" ]]; then
    mkdir -p "$OUT/systemd"
    rsync -a --delete "$ROOT/deploy/systemd/" "$OUT/systemd/"
fi

if [[ ! -f "$OUT/.env" ]]; then
    cp "$ROOT/.env.example" "$OUT/.env"
    echo "Created .env from .env.example: set APP_KEY, the database and PUBLIC_DISK_ROOT before starting."
fi
cp "$ROOT/.env.example" "$OUT/.env.example"

# .env 由使用者維護，只提醒新版 .env.example 多了哪些設定
missing="$(comm -23 \
    <(grep -oE '^[A-Z][A-Z0-9_]*=' "$ROOT/.env.example" | sort -u) \
    <(grep -oE '^[A-Z][A-Z0-9_]*=' "$OUT/.env" | sort -u) | tr -d '=' | tr '\n' ' ')"
if [[ -n "$missing" ]]; then
    echo "Note: $OUT/.env has none of: $missing(see .env.example)"
fi

step "Done"
ls -lh "$OUT/server" | awk '{print "server       " $5 "  " $6 " " $7 " " $8}'
echo "views        $(find "$OUT/resources/views" -type f | wc -l | tr -d ' ') files"
echo "public       $(find "$OUT/public" -type f | wc -l | tr -d ' ') files"
echo "compose      compose-db.yaml + $(find "$OUT/database" "$OUT/docker" -type f | wc -l | tr -d ' ') files"
echo
echo "Start it from the package directory (relative paths in .env resolve from there):"
echo "    cd \"$OUT\" && docker compose -f compose-db.yaml up -d --build   # PostgreSQL (pg_jieba+pgvector), ClickHouse, MarkItDown"
echo "    cd \"$OUT\" && ./scripts/setup-llm.sh --profile auto             # macOS/Linux AI runtime (mac | nvidia | cpu)"
echo "    # Windows PowerShell: .\\scripts\\setup-llm.ps1 -Profile auto     # Windows AI runtime (nvidia | cpu)"
echo "    cd \"$OUT\" && ./server migrate --force"
echo "    cd \"$OUT\" && ./server knowledge:sync-embeddings --sync         # backfill semantic vectors (optional)"
echo "    cd \"$OUT\" && ./server serve:all                                # Web + Queue Worker + Scheduler"
echo "    cd \"$OUT\" && ./server serve                                    # Web only (use systemd/ units for split services)"
