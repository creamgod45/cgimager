#!/usr/bin/env python3
"""Compare Human vs AI-agent (Playwright / CDP) behavioral fingerprints in ClickHouse.

Zero external dependencies (pure Python stdlib). Reads directly from ClickHouse HTTP API
(`CLICKHOUSE_URL`, default http://127.0.0.1:8123) and computes per-actor statistics plus
Cohen's d effect sizes to rank the strongest behavioral discriminators.

Usage:
    python3 scripts/compare-human-vs-ai.py
    python3 scripts/compare-human-vs-ai.py --only-recent-human
"""

from __future__ import annotations

import argparse
import base64
import json
import math
import os
import statistics
import sys
import urllib.parse
import urllib.request
from collections import defaultdict

FEATURES: list[tuple[str, str, str]] = [
    ("webdriver_flag", "Env", "navigator.webdriver"),
    ("plugins_count", "Env", "navigator.plugins.length"),
    ("languages_count", "Env", "navigator.languages.length"),
    ("untrusted_event_ratio", "Auth", "isTrusted === false ratio"),
    ("zero_move_click_ratio", "Mouse", "Clicks with 0 approach moves"),
    ("zero_pressure_click_ratio", "Mouse", "Clicks with pressure === 0"),
    ("synthetic_input_ratio", "Keys", "Input without keydown/paste"),
    ("pointer_samples", "Mouse", "Pointer samples / window"),
    ("pointer_speed_median", "Mouse", "Median pointer speed (px/ms)"),
    ("pointer_straightness", "Mouse", "Path straightness (0..1)"),
    ("pointer_micro_jitter_ratio", "Mouse", "Micro-jitter (<3px) ratio"),
    ("pointer_jerk_mean", "Mouse", "Mean pointer jerk"),
    ("approach_decel_ratio", "Mouse", "Click approach deceleration"),
    ("click_hold_median", "Mouse", "Click hold duration (ms)"),
    ("click_hesitation_median", "Mouse", "Pre-click hesitation (ms)"),
    ("key_count", "Keys", "Keystrokes / window"),
    ("dwell_median", "Keys", "Key dwell median (ms)"),
    ("flight_median", "Keys", "Key flight median (ms)"),
    ("kdkd_median", "Keys", "Key-down to key-down (ms)"),
    ("key_overlap_ratio", "Keys", "Key rollover overlap ratio"),
    ("scroll_count", "Scroll", "Scroll events / window"),
    ("scroll_dir_changes", "Scroll", "Scroll direction reversals"),
    ("type_to_move_median", "Seq", "Type -> move latency (ms)"),
    ("idle_ratio", "Time", "Idle fraction (0..1)"),
]


def query_clickhouse(sql: str, url: str, db: str, user: str, password: str) -> list[dict]:
    params = urllib.parse.urlencode({"database": db, "query": f"{sql} FORMAT JSONEachRow"})
    full_url = f"{url.rstrip('/')}/?{params}"
    token = base64.b64encode(f"{user}:{password}".encode("utf-8")).decode("ascii")
    req = urllib.request.Request(full_url, headers={"Authorization": f"Basic {token}"})
    with urllib.request.urlopen(req, timeout=10) as resp:
        text = resp.read().decode("utf-8")
    rows = []
    for line in text.splitlines():
        line = line.strip()
        if line:
            rows.append(json.loads(line))
    return rows


def mean_std(values: list[float]) -> tuple[float, float]:
    if not values:
        return 0.0, 0.0
    m = sum(values) / len(values)
    if len(values) < 2:
        return m, 0.0
    var = sum((x - m) ** 2 for x in values) / (len(values) - 1)
    return m, math.sqrt(var)


def cohens_d(a: list[float], b: list[float]) -> float:
    if len(a) < 2 or len(b) < 2:
        return 0.0
    ma, sa = mean_std(a)
    mb, sb = mean_std(b)
    pooled = math.sqrt(((len(a) - 1) * sa * sa + (len(b) - 1) * sb * sb) / (len(a) + len(b) - 2))
    if pooled == 0.0:
        if ma == mb:
            return 0.0
        return math.copysign(9.99, mb - ma)
    return (mb - ma) / pooled


def fmt(val: float) -> str:
    if abs(val) >= 100:
        return f"{val:7.1f}"
    if abs(val) >= 10:
        return f"{val:7.2f}"
    return f"{val:7.3f}"


def main() -> int:
    parser = argparse.ArgumentParser(description="Compare Human vs AI-agent fingerprints in ClickHouse.")
    parser.add_argument("--url", default=os.environ.get("CLICKHOUSE_URL", "http://127.0.0.1:8123"))
    parser.add_argument("--db", default=os.environ.get("CLICKHOUSE_DATABASE", "biometrics"))
    parser.add_argument("--user", default=os.environ.get("CLICKHOUSE_USER", "biometrics"))
    parser.add_argument("--password", default=os.environ.get("CLICKHOUSE_PASSWORD", "biometrics"))
    parser.add_argument(
        "--only-v4-human",
        action="store_true",
        help="Compare only human windows that carry v4 env signals (languages_count > 0 or hardware_concurrency > 0).",
    )
    args = parser.parse_args()

    try:
        rows = query_clickhouse("SELECT * FROM behavioral_windows ORDER BY recorded_at ASC", args.url, args.db, args.user, args.password)
        traj_counts = query_clickhouse(
            "SELECT actor_label, count() AS cnt FROM behavioral_trajectories GROUP BY actor_label",
            args.url,
            args.db,
            args.user,
            args.password,
        )
        key_counts = query_clickhouse(
            "SELECT actor_label, count() AS cnt FROM behavioral_keystroke_sequences GROUP BY actor_label",
            args.url,
            args.db,
            args.user,
            args.password,
        )
    except Exception as exc:
        print(f"Failed to query ClickHouse at {args.url}: {exc}", file=sys.stderr)
        return 1

    by_actor: dict[str, list[dict]] = defaultdict(list)
    for row in rows:
        label = row.get("actor_label") or "human"
        if label == "human" and args.only_v4_human:
            if (row.get("languages_count") or 0) == 0 and (row.get("hardware_concurrency") or 0) == 0:
                continue
        by_actor[label].append(row)

    traj_map = {r["actor_label"]: int(r["cnt"]) for r in traj_counts}
    key_map = {r["actor_label"]: int(r["cnt"]) for r in key_counts}

    print("=== ClickHouse Behavioral Biometrics Inventory ===")
    print(f"{'actor_label':<16} {'windows':>8} {'sessions':>9} {'trajectories':>13} {'key_seqs':>9}")
    for label in sorted(by_actor.keys()):
        group = by_actor[label]
        sessions = len({r.get("session_id", "") for r in group})
        print(
            f"{label:<16} {len(group):>8} {sessions:>9} {traj_map.get(label, 0):>13} {key_map.get(label, 0):>9}"
        )

    humans = by_actor.get("human", [])
    ai_rows = [r for lbl, grp in by_actor.items() if lbl != "human" for r in grp]

    if not humans or not ai_rows:
        print("\nNeed both 'human' and at least one AI actor (e.g. 'ai_playwright') to compute comparison.")
        return 0

    ai_labels = ", ".join(sorted(lbl for lbl in by_actor if lbl != "human"))
    print(f"\n=== Human (n={len(humans)}) vs AI [{ai_labels}] (n={len(ai_rows)}) ===")
    print(
        f"{'Feature':<28} {'Group':<6} {'Human Mean':>10} {'Human Med':>10} "
        f"{'AI Mean':>10} {'AI Med':>10} {'Cohen d':>9}"
    )
    print("-" * 92)

    ranked: list[tuple[float, str, str, float, float, float, float, float]] = []
    for col, group, desc in FEATURES:
        h_vals = [float(r.get(col) or 0.0) for r in humans]
        a_vals = [float(r.get(col) or 0.0) for r in ai_rows]
        h_mean, _ = mean_std(h_vals)
        a_mean, _ = mean_std(a_vals)
        h_med = statistics.median(h_vals) if h_vals else 0.0
        a_med = statistics.median(a_vals) if a_vals else 0.0
        d = cohens_d(h_vals, a_vals)
        ranked.append((abs(d), col, group, h_mean, h_med, a_mean, a_med, d))

    for _, col, group, h_mean, h_med, a_mean, a_med, d in sorted(ranked, key=lambda x: x[0], reverse=True):
        print(
            f"{col:<28} {group:<6} {fmt(h_mean):>10} {fmt(h_med):>10} "
            f"{fmt(a_mean):>10} {fmt(a_med):>10} {d:>+9.2f}"
        )

    print("\nNote: |Cohen's d| >= 0.8 indicates a large separation between Human and AI behavior.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
