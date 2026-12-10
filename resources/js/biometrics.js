/**
 * Behavioral biometrics feature collector (privacy-safe: aggregates timing and motion
 * statistics in the browser, never records raw keystrokes or password fields).
 */

const ENDPOINT = '/telemetry/biometrics';
const WINDOW_MS = 15_000;
const POINTER_THROTTLE_MS = 24;
const IDLE_THRESHOLD_MS = 2_000;
const MAX_SAMPLES = 400;
const MAX_ACTIONS = 64;
const SESSION_KEY = 'cg_biometrics_session_id';

function getSessionId() {
    try {
        let id = window.sessionStorage.getItem(SESSION_KEY);
        if (!id) {
            id =
                typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function'
                    ? crypto.randomUUID()
                    : `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`;
            window.sessionStorage.setItem(SESSION_KEY, id);
        }
        return id;
    } catch {
        return `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`;
    }
}

function getCsrfToken() {
    const meta = document.querySelector('meta[name="csrf-token"]');
    return meta ? meta.getAttribute('content') || '' : '';
}

function isSensitiveTarget(target) {
    if (!(target instanceof HTMLInputElement)) {
        return false;
    }
    return target.type === 'password';
}

function quantile(sorted, p) {
    if (sorted.length === 0) {
        return 0;
    }
    const idx = (sorted.length - 1) * p;
    const lo = Math.floor(idx);
    const hi = Math.ceil(idx);
    if (lo === hi) {
        return sorted[lo];
    }
    return sorted[lo] + (sorted[hi] - sorted[lo]) * (idx - lo);
}

function summarize(values) {
    if (values.length === 0) {
        return { median: 0, iqr: 0, mean: 0, std: 0, p90: 0 };
    }
    const sorted = [...values].sort((a, b) => a - b);
    const median = quantile(sorted, 0.5);
    const iqr = quantile(sorted, 0.75) - quantile(sorted, 0.25);
    const p90 = quantile(sorted, 0.9);
    let sum = 0;
    for (const v of sorted) {
        sum += v;
    }
    const mean = sum / sorted.length;
    let sq = 0;
    for (const v of sorted) {
        const diff = v - mean;
        sq += diff * diff;
    }
    const std = Math.sqrt(sq / sorted.length);
    return { median, iqr, mean, std, p90 };
}

function round3(value) {
    if (!Number.isFinite(value)) {
        return 0;
    }
    return Math.round(value * 1000) / 1000;
}

function pushBounded(list, value) {
    if (list.length < MAX_SAMPLES && Number.isFinite(value)) {
        list.push(value);
    }
}

export function bootBiometrics() {
    if (typeof window === 'undefined' || typeof document === 'undefined') {
        return;
    }

    const sessionId = getSessionId();
    const pageStart = performance.now();
    let firstActionMs = null;
    let firstActionReported = false;

    const activeKeyDown = new Map();
    let lastKeyUpAt = null;
    let lastActivityAt = pageStart;
    let lastPointerMoveAt = 0;
    let lastPointerPoint = null;
    let prevVelocity = null;
    let prevAngle = null;
    let pointerDownAt = null;
    let lastScrollAt = null;
    let lastScrollY = window.scrollY;
    let lastScrollDir = 0;
    let recentTabAt = 0;

    let state = createWindowState(pageStart);

    function createWindowState(now) {
        return {
            startedAt: now,
            pointerType: 'unknown',
            keyCount: 0,
            backspaceCount: 0,
            dwells: [],
            flights: [],
            pasteCount: 0,
            pointerSamples: 0,
            pointerSpeeds: [],
            pointerAccels: [],
            pointerCurvatures: [],
            pathLength: 0,
            firstPoint: null,
            lastPoint: null,
            clickCount: 0,
            clickHolds: [],
            clickHesitations: [],
            scrollCount: 0,
            scrollSpeeds: [],
            scrollDirChanges: 0,
            focusSwitches: 0,
            tabFocusSwitches: 0,
            idleMs: 0,
            actions: [],
        };
    }

    function markActivity(now, actionName) {
        if (firstActionMs === null) {
            firstActionMs = Math.max(0, Math.round(now - pageStart));
        }
        const gap = now - lastActivityAt;
        if (gap > IDLE_THRESHOLD_MS) {
            state.idleMs += gap;
        }
        lastActivityAt = now;

        const lastAction = state.actions[state.actions.length - 1];
        if (actionName && lastAction !== actionName && state.actions.length < MAX_ACTIONS) {
            state.actions.push(actionName);
        }
    }

    function onKeyDown(event) {
        if (event.repeat || isSensitiveTarget(event.target)) {
            return;
        }
        const now = performance.now();
        markActivity(now, 'type');

        if (event.key === 'Tab') {
            recentTabAt = now;
        }
        if (event.key === 'Backspace' || event.key === 'Delete') {
            state.backspaceCount += 1;
        }
        state.keyCount += 1;

        if (lastKeyUpAt !== null) {
            const flight = now - lastKeyUpAt;
            if (flight >= 0 && flight <= 10_000) {
                pushBounded(state.flights, flight);
            }
        }
        // Track down timestamp by physical code so timing works without inspecting text.
        if (event.code) {
            activeKeyDown.set(event.code, now);
        }
    }

    function onKeyUp(event) {
        if (isSensitiveTarget(event.target)) {
            return;
        }
        const now = performance.now();
        lastKeyUpAt = now;

        if (event.code && activeKeyDown.has(event.code)) {
            const dwell = now - activeKeyDown.get(event.code);
            activeKeyDown.delete(event.code);
            if (dwell >= 0 && dwell <= 5_000) {
                pushBounded(state.dwells, dwell);
            }
        }
    }

    function onPaste(event) {
        if (isSensitiveTarget(event.target)) {
            return;
        }
        const now = performance.now();
        markActivity(now, 'paste');
        state.pasteCount += 1;
    }

    function onPointerMove(event) {
        const now = performance.now();
        if (now - lastPointerMoveAt < POINTER_THROTTLE_MS) {
            return;
        }
        lastPointerMoveAt = now;
        if (event.pointerType) {
            state.pointerType = event.pointerType;
        }
        markActivity(now, 'move');

        const pt = { x: event.clientX, y: event.clientY, t: now };
        state.pointerSamples += 1;
        if (!state.firstPoint) {
            state.firstPoint = pt;
        }
        state.lastPoint = pt;

        if (lastPointerPoint) {
            const dt = pt.t - lastPointerPoint.t;
            if (dt > 0 && dt < 2_000) {
                const dx = pt.x - lastPointerPoint.x;
                const dy = pt.y - lastPointerPoint.y;
                const dist = Math.hypot(dx, dy);
                if (dist > 0) {
                    state.pathLength += dist;
                    const speed = dist / dt;
                    pushBounded(state.pointerSpeeds, speed);

                    if (prevVelocity !== null) {
                        pushBounded(state.pointerAccels, Math.abs(speed - prevVelocity) / dt);
                    }
                    prevVelocity = speed;

                    const angle = Math.atan2(dy, dx);
                    if (prevAngle !== null) {
                        let diff = Math.abs(angle - prevAngle);
                        if (diff > Math.PI) {
                            diff = 2 * Math.PI - diff;
                        }
                        pushBounded(state.pointerCurvatures, diff);
                    }
                    prevAngle = angle;
                }
            } else {
                prevVelocity = null;
                prevAngle = null;
            }
        }
        lastPointerPoint = pt;
    }

    function onPointerDown(event) {
        const now = performance.now();
        if (event.pointerType) {
            state.pointerType = event.pointerType;
        }
        markActivity(now, 'click');
        pointerDownAt = now;

        if (lastPointerPoint) {
            const hesitation = now - lastPointerPoint.t;
            if (hesitation >= 0 && hesitation <= 15_000) {
                pushBounded(state.clickHesitations, hesitation);
            }
        }
    }

    function onPointerUp() {
        const now = performance.now();
        state.clickCount += 1;
        if (pointerDownAt !== null) {
            const hold = now - pointerDownAt;
            pointerDownAt = null;
            if (hold >= 0 && hold <= 5_000) {
                pushBounded(state.clickHolds, hold);
            }
        }
    }

    function onScroll() {
        const now = performance.now();
        const y = window.scrollY;
        const dy = y - lastScrollY;
        lastScrollY = y;
        if (dy === 0) {
            return;
        }
        markActivity(now, 'scroll');
        state.scrollCount += 1;

        const dir = dy > 0 ? 1 : -1;
        if (lastScrollDir !== 0 && dir !== lastScrollDir) {
            state.scrollDirChanges += 1;
        }
        lastScrollDir = dir;

        if (lastScrollAt !== null) {
            const dt = now - lastScrollAt;
            if (dt > 0 && dt < 2_000) {
                pushBounded(state.scrollSpeeds, Math.abs(dy) / dt);
            }
        }
        lastScrollAt = now;
    }

    function onFocusIn() {
        const now = performance.now();
        markActivity(now, 'focus');
        state.focusSwitches += 1;
        if (now - recentTabAt <= 250) {
            state.tabFocusSwitches += 1;
        }
    }

    function flush(useKeepalive) {
        const now = performance.now();
        const hasInteraction =
            state.keyCount > 0 ||
            state.clickCount > 0 ||
            state.pointerSamples > 0 ||
            state.scrollCount > 0 ||
            state.focusSwitches > 0;

        if (!hasInteraction) {
            state = createWindowState(now);
            lastActivityAt = now;
            return;
        }

        const csrfToken = getCsrfToken();
        if (!csrfToken) {
            state = createWindowState(now);
            return;
        }

        const windowMs = Math.max(1, Math.round(now - state.startedAt));
        const tailIdle = now - lastActivityAt;
        const totalIdleMs = state.idleMs + (tailIdle > IDLE_THRESHOLD_MS ? tailIdle : 0);
        const idleRatio = Math.min(1, Math.max(0, totalIdleMs / windowMs));

        const dwellStats = summarize(state.dwells);
        const flightStats = summarize(state.flights);
        const speedStats = summarize(state.pointerSpeeds);
        const accelStats = summarize(state.pointerAccels);
        const curveStats = summarize(state.pointerCurvatures);
        const holdStats = summarize(state.clickHolds);
        const hesitationStats = summarize(state.clickHesitations);
        const scrollStats = summarize(state.scrollSpeeds);

        let straightness = 0;
        if (state.firstPoint && state.lastPoint && state.pathLength > 0) {
            const disp = Math.hypot(state.lastPoint.x - state.firstPoint.x, state.lastPoint.y - state.firstPoint.y);
            straightness = Math.min(1, disp / state.pathLength);
        }

        const wall = new Date();
        const payload = {
            session_id: sessionId,
            page_path: window.location.pathname || '/',
            local_hour: wall.getHours(),
            local_dow: wall.getDay(),
            tz_offset_min: wall.getTimezoneOffset(),
            window_ms: windowMs,
            viewport_w: Math.min(65_535, Math.max(0, Math.round(window.innerWidth || 0))),
            viewport_h: Math.min(65_535, Math.max(0, Math.round(window.innerHeight || 0))),
            dpr: round3(window.devicePixelRatio || 1),
            pointer_type: state.pointerType,

            key_count: Math.min(65_535, state.keyCount),
            backspace_ratio: state.keyCount > 0 ? round3(state.backspaceCount / state.keyCount) : 0,
            dwell_median: round3(dwellStats.median),
            dwell_iqr: round3(dwellStats.iqr),
            dwell_mean: round3(dwellStats.mean),
            dwell_std: round3(dwellStats.std),
            flight_median: round3(flightStats.median),
            flight_iqr: round3(flightStats.iqr),
            flight_mean: round3(flightStats.mean),
            flight_std: round3(flightStats.std),
            digraph_p90: round3(flightStats.p90),
            paste_count: Math.min(65_535, state.pasteCount),

            pointer_samples: Math.min(65_535, state.pointerSamples),
            pointer_speed_median: round3(speedStats.median),
            pointer_speed_iqr: round3(speedStats.iqr),
            pointer_speed_p90: round3(speedStats.p90),
            pointer_accel_mean: round3(accelStats.mean),
            pointer_accel_std: round3(accelStats.std),
            pointer_curvature_mean: round3(curveStats.mean),
            pointer_straightness: round3(straightness),
            click_count: Math.min(65_535, state.clickCount),
            click_hold_median: round3(holdStats.median),
            click_hold_iqr: round3(holdStats.iqr),
            click_hesitation_median: round3(hesitationStats.median),

            scroll_count: Math.min(65_535, state.scrollCount),
            scroll_speed_median: round3(scrollStats.median),
            scroll_speed_iqr: round3(scrollStats.iqr),
            scroll_dir_changes: Math.min(65_535, state.scrollDirChanges),

            first_action_ms: !firstActionReported && firstActionMs !== null ? firstActionMs : null,
            focus_switches: Math.min(65_535, state.focusSwitches),
            tab_nav_ratio: state.focusSwitches > 0 ? round3(state.tabFocusSwitches / state.focusSwitches) : 0,
            idle_ratio: round3(idleRatio),
            action_sequence: state.actions,
        };

        if (payload.first_action_ms !== null) {
            firstActionReported = true;
        }

        state = createWindowState(now);
        lastActivityAt = now;
        prevVelocity = null;
        prevAngle = null;

        fetch(ENDPOINT, {
            method: 'POST',
            credentials: 'same-origin',
            keepalive: useKeepalive,
            headers: {
                'Content-Type': 'application/json',
                Accept: 'application/json',
                'X-CSRF-TOKEN': csrfToken,
            },
            body: JSON.stringify(payload),
        }).catch(() => {
            // Silently drop network errors so telemetry never disturbs the page.
        });
    }

    document.addEventListener('keydown', onKeyDown, true);
    document.addEventListener('keyup', onKeyUp, true);
    document.addEventListener('paste', onPaste, true);
    document.addEventListener('pointermove', onPointerMove, { passive: true });
    document.addEventListener('pointerdown', onPointerDown, { passive: true });
    document.addEventListener('pointerup', onPointerUp, { passive: true });
    window.addEventListener('scroll', onScroll, { passive: true });
    document.addEventListener('focusin', onFocusIn, true);

    window.setInterval(() => flush(false), WINDOW_MS);

    document.addEventListener('visibilitychange', () => {
        if (document.visibilityState === 'hidden') {
            flush(true);
        }
    });
    window.addEventListener('pagehide', () => flush(true));
}
