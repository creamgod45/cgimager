#!/usr/bin/env bash
# Starts the application binary, runs the Playwright route benchmark against it and stops it.
#
#   cargo build --release
#   scripts/bench/run.sh target/release/cg-component-starter before-debug debug
#   scripts/bench/run.sh target/release/cg-component-starter after-production production precache
#
# Modes: `debug` (APP_DEBUG=true) or `production` (APP_DEBUG=false). Guest pages are measured
# as a guest; the dashboard signs in through /login, registering the bench user the first time.
# `precache` runs `view:cache` before serving; without it, `view:clear` runs.
# Results go to benchmarks/data/<label>.json; turn them into Markdown with scripts/bench/report.mjs.
set -euo pipefail

BIN=$(realpath "$1") LABEL=$2 MODE=$3 PRECACHE=${4:-}
cd "$(dirname "$0")/../.."

if [ "$MODE" = debug ]; then
    export APP_DEBUG=true APP_ENV=local
else
    export APP_DEBUG=false APP_ENV=production
fi
export LOG_LEVEL=warn

# Builds from before the view cache have no `view:clear`.
"$BIN" view:clear >/dev/null 2>&1 || true
if [ "$PRECACHE" = precache ]; then
    "$BIN" view:cache >/dev/null
fi

"$BIN" serve >"storage/logs/bench-$LABEL.log" 2>&1 &
SERVER=$!
trap 'kill $SERVER 2>/dev/null || true' EXIT
until curl -s -o /dev/null "http://localhost:8000/up"; do sleep 0.5; done

node scripts/bench/routes.mjs --base "http://localhost:8000" --label "$LABEL" \
    --routes /,/login,/register --auth-routes /dashboard/home,/dashboard/files \
    --login-url /login --register-url /register --email bench@example.com --password bench-password-123 \
    --out "benchmarks/data/$LABEL.json"
