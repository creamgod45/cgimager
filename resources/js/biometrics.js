/**
 * Behavioral biometrics feature collector (privacy-safe: aggregates timing and motion
 * statistics in the browser and captures relative pointer trajectories only;
 * never records raw keystrokes, absolute UI targets, or password fields).
 */

const ENDPOINT = '/telemetry/biometrics';
const WINDOW_MS = 15_000;
const POINTER_THROTTLE_MS = 16;
const IDLE_THRESHOLD_MS = 2_000;
const MAX_SAMPLES = 500;
const MAX_ACTIONS = 64;
const MAX_TRAJECTORIES = 16;
const MIN_TRAJECTORY_POINTS = 4;
const MAX_TRAJECTORY_POINTS = 128;
const MAX_KEYSTROKE_SEQUENCES = 8;
const MIN_KEYSTROKE_EVENTS = 4;
const MAX_KEYSTROKE_EVENTS = 128;
const KEYSTROKE_BURST_GAP_MS = 3_000;
const APPROACH_WINDOW_MS = 2_500;
const MICRO_JITTER_PX = 3;
const SESSION_KEY = 'cg_biometrics_session_id';
const ACTOR_LABEL_KEY = 'cg_biometrics_actor_label';
const ALLOWED_ACTOR_LABELS = new Set(['human', 'ai_playwright', 'ai_cdp', 'ai_browser', 'bot_script']);
const OFFLINE_QUEUE_KEY = 'cg_biometrics_pending_v1';
const MAX_OFFLINE_QUEUE = 20;

function resolveActorLabel() {
    try {
        const params = new URLSearchParams(window.location.search);
        const raw = (params.get('bio_actor') || '').trim().toLowerCase();
        if (raw && ALLOWED_ACTOR_LABELS.has(raw)) {
            window.sessionStorage.setItem(ACTOR_LABEL_KEY, raw);
            return raw;
        }
        const stored = (window.sessionStorage.getItem(ACTOR_LABEL_KEY) || '').trim().toLowerCase();
        if (stored && ALLOWED_ACTOR_LABELS.has(stored)) {
            return stored;
        }
    } catch {
        // Ignore storage restrictions.
    }
    return 'human';
}

function collectEnvSignals() {
    const nav = typeof navigator !== 'undefined' ? navigator : null;
    const webdriverFlag = nav && nav.webdriver === true ? 1 : 0;
    const languagesCount = nav && Array.isArray(nav.languages) ? Math.min(255, nav.languages.length) : 0;
    const pluginsCount = nav && nav.plugins ? Math.min(255, nav.plugins.length) : 0;
    const hardwareConcurrency = nav ? Math.min(255, Math.max(0, Math.round(Number(nav.hardwareConcurrency) || 0))) : 0;
    const maxTouchPoints = nav ? Math.min(255, Math.max(0, Math.round(Number(nav.maxTouchPoints) || 0))) : 0;
    const pointerFineMatch =
        typeof window !== 'undefined' &&
        typeof window.matchMedia === 'function' &&
        window.matchMedia('(pointer: fine)').matches
            ? 1
            : 0;
    return {
        webdriver_flag: webdriverFlag,
        languages_count: languagesCount,
        plugins_count: pluginsCount,
        hardware_concurrency: hardwareConcurrency,
        max_touch_points: maxTouchPoints,
        pointer_fine_match: pointerFineMatch,
    };
}

function readOfflineQueue() {
    try {
        const raw = window.localStorage.getItem(OFFLINE_QUEUE_KEY);
        if (!raw) {
            return [];
        }
        const parsed = JSON.parse(raw);
        return Array.isArray(parsed) ? parsed : [];
    } catch {
        return [];
    }
}

function writeOfflineQueue(items) {
    try {
        if (items.length === 0) {
            window.localStorage.removeItem(OFFLINE_QUEUE_KEY);
        } else {
            window.localStorage.setItem(OFFLINE_QUEUE_KEY, JSON.stringify(items.slice(-MAX_OFFLINE_QUEUE)));
        }
    } catch {
        // Ignore quota or storage restrictions.
    }
}

function enqueueOffline(payload) {
    const queue = readOfflineQueue();
    queue.push(payload);
    writeOfflineQueue(queue);
}

async function sendPayload(payload, csrfToken, useKeepalive) {
    const response = await fetch(ENDPOINT, {
        method: 'POST',
        credentials: 'same-origin',
        keepalive: useKeepalive,
        headers: {
            'Content-Type': 'application/json',
            Accept: 'application/json',
            'X-CSRF-TOKEN': csrfToken,
        },
        body: JSON.stringify(payload),
    });
    if (!response.ok && response.status >= 500) {
        throw new Error(`HTTP ${response.status}`);
    }
}

async function drainOfflineQueue() {
    if (typeof navigator !== 'undefined' && navigator.onLine === false) {
        return;
    }
    const csrfToken = getCsrfToken();
    if (!csrfToken) {
        return;
    }
    const queue = readOfflineQueue();
    if (queue.length === 0) {
        return;
    }
    writeOfflineQueue([]);
    const remaining = [];
    for (const item of queue) {
        try {
            await sendPayload(item, csrfToken, false);
        } catch {
            remaining.push(item);
        }
    }
    if (remaining.length > 0) {
        writeOfflineQueue(remaining);
    }
}

const LEFT_HAND_CODES = new Set([
    'Backquote',
    'Digit1',
    'Digit2',
    'Digit3',
    'Digit4',
    'Digit5',
    'Tab',
    'KeyQ',
    'KeyW',
    'KeyE',
    'KeyR',
    'KeyT',
    'CapsLock',
    'KeyA',
    'KeyS',
    'KeyD',
    'KeyF',
    'KeyG',
    'ShiftLeft',
    'KeyZ',
    'KeyX',
    'KeyC',
    'KeyV',
    'KeyB',
    'ControlLeft',
    'AltLeft',
    'MetaLeft',
]);

const RIGHT_HAND_CODES = new Set([
    'Digit6',
    'Digit7',
    'Digit8',
    'Digit9',
    'Digit0',
    'Minus',
    'Equal',
    'KeyY',
    'KeyU',
    'KeyI',
    'KeyO',
    'KeyP',
    'BracketLeft',
    'BracketRight',
    'Backslash',
    'KeyH',
    'KeyJ',
    'KeyK',
    'KeyL',
    'Semicolon',
    'Quote',
    'KeyN',
    'KeyM',
    'Comma',
    'Period',
    'Slash',
    'ShiftRight',
    'ControlRight',
    'AltRight',
    'MetaRight',
]);

function classifyKeyZone(code) {
    if (code === 'Space') {
        return 'space';
    }
    if (code === 'Enter' || code === 'NumpadEnter') {
        return 'enter';
    }
    if (code === 'Backspace' || code === 'Delete') {
        return 'backspace';
    }
    if (LEFT_HAND_CODES.has(code)) {
        return 'left';
    }
    if (RIGHT_HAND_CODES.has(code)) {
        return 'right';
    }
    return 'other';
}

function buildKeystrokeSequence(events) {
    const completed = events.filter((item) => item.dwellMs !== null).slice(-MAX_KEYSTROKE_EVENTS);
    if (completed.length < MIN_KEYSTROKE_EVENTS) {
        return null;
    }
    const dwellMs = [];
    const kdkdMs = [];
    const overlap = [];
    const keyZone = [];
    let durationMs = 0;
    for (let i = 0; i < completed.length; i += 1) {
        const item = completed[i];
        const kdkd = i === 0 ? 0 : Math.min(10_000, Math.max(0, Math.round(item.kdkdMs)));
        durationMs += kdkd;
        dwellMs.push(Math.min(5_000, Math.max(0, Math.round(item.dwellMs))));
        kdkdMs.push(kdkd);
        overlap.push(item.overlap ? 1 : 0);
        keyZone.push(item.zone);
    }
    const lastDwell = dwellMs[dwellMs.length - 1] || 0;
    return {
        duration_ms: Math.min(60_000, durationMs + lastDwell),
        dwell_ms: dwellMs,
        kdkd_ms: kdkdMs,
        overlap,
        key_zone: keyZone,
    };
}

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

function meanOf(values) {
    if (values.length === 0) {
        return 0;
    }
    let sum = 0;
    for (const v of values) {
        sum += v;
    }
    return sum / values.length;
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

function buildTrajectory(steps, triggerKind, pointerType) {
    if (steps.length < MIN_TRAJECTORY_POINTS) {
        return null;
    }
    const slice = steps.slice(-MAX_TRAJECTORY_POINTS);
    const dx = [];
    const dy = [];
    const dtMs = [];
    const speed = [];
    let durationMs = 0;
    for (const step of slice) {
        const dt = Math.min(5_000, Math.max(1, Math.round(step.dt)));
        durationMs += dt;
        dx.push(round3(step.dx));
        dy.push(round3(step.dy));
        dtMs.push(dt);
        speed.push(round3(step.speed));
    }
    return {
        trigger_kind: triggerKind,
        pointer_type: pointerType,
        duration_ms: durationMs,
        dx,
        dy,
        dt_ms: dtMs,
        speed,
    };
}

export function bootBiometrics() {
    if (typeof window === 'undefined' || typeof document === 'undefined') {
        return;
    }

    const sessionId = getSessionId();
    const actorLabel = resolveActorLabel();
    const envSignals = collectEnvSignals();
    const pageStart = performance.now();
    let firstActionMs = null;
    let firstActionReported = false;

    const activeKeyDown = new Map();
    let lastKeyDownAt = null;
    let lastKeyUpAt = null;
    let lastPasteAt = null;
    let currentKeyBurst = [];
    let awaitingTypeToMove = false;
    let lastActivityAt = pageStart;
    let lastActionTransitionAt = pageStart;
    let lastPointerMoveAt = 0;
    let lastPointerPoint = null;
    let prevVelocity = null;
    let prevAccel = null;
    let prevAngle = null;
    let pointerDownAt = null;
    let pointerHeld = false;
    let recentSteps = [];
    let dragSteps = [];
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
            overlapCount: 0,
            dwells: [],
            flights: [],
            kdkds: [],
            spaceDwells: [],
            enterDwells: [],
            backspaceDwells: [],
            backspaceFlights: [],
            pasteCount: 0,
            pointerSamples: 0,
            pointerMoveSteps: 0,
            microJitterSteps: 0,
            pointerSpeeds: [],
            pointerAccels: [],
            pointerJerks: [],
            pointerCurvatures: [],
            approachDecelRatios: [],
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
            actionDeltasMs: [],
            typeToMoveDeltas: [],
            trajectories: [],
            keystrokeSequences: [],
            observedEvents: 0,
            untrustedEvents: 0,
            pointerDownCount: 0,
            zeroMoveClicks: 0,
            zeroPressureClicks: 0,
            inputEventCount: 0,
            syntheticInputCount: 0,
        };
    }

    function trackTrust(event) {
        state.observedEvents += 1;
        if (event && event.isTrusted === false) {
            state.untrustedEvents += 1;
        }
    }

    function sealKeyBurst() {
        if (
            currentKeyBurst.length >= MIN_KEYSTROKE_EVENTS &&
            state.keystrokeSequences.length < MAX_KEYSTROKE_SEQUENCES
        ) {
            const seq = buildKeystrokeSequence(currentKeyBurst);
            if (seq) {
                state.keystrokeSequences.push(seq);
            }
        }
        currentKeyBurst = [];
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
            const delta = state.actions.length === 0 ? 0 : Math.max(0, Math.round(now - lastActionTransitionAt));
            state.actions.push(actionName);
            state.actionDeltasMs.push(delta);
            lastActionTransitionAt = now;
        }
    }

    function onKeyDown(event) {
        if (event.repeat || isSensitiveTarget(event.target)) {
            return;
        }
        trackTrust(event);
        const now = performance.now();
        markActivity(now, 'type');

        if (event.key === 'Tab') {
            recentTabAt = now;
        }
        const isBackspace = event.key === 'Backspace' || event.key === 'Delete';
        if (isBackspace) {
            state.backspaceCount += 1;
        }
        const hadOverlap = activeKeyDown.size > 0;
        if (hadOverlap) {
            state.overlapCount += 1;
        }
        state.keyCount += 1;

        let burstKdkd = 0;
        if (lastKeyDownAt !== null) {
            const kdkd = now - lastKeyDownAt;
            if (kdkd > KEYSTROKE_BURST_GAP_MS) {
                sealKeyBurst();
            } else if (kdkd >= 0) {
                burstKdkd = kdkd;
            }
            if (kdkd >= 0 && kdkd <= 10_000) {
                pushBounded(state.kdkds, kdkd);
                if (isBackspace) {
                    pushBounded(state.backspaceFlights, kdkd);
                }
            }
        }
        lastKeyDownAt = now;

        if (lastKeyUpAt !== null) {
            const flight = now - lastKeyUpAt;
            if (flight >= 0 && flight <= 10_000) {
                pushBounded(state.flights, flight);
            }
        }
        // Track down timestamp by physical code so timing works without inspecting text.
        if (event.code) {
            const entry = {
                downAt: now,
                kdkdMs: currentKeyBurst.length === 0 ? 0 : burstKdkd,
                overlap: hadOverlap,
                zone: classifyKeyZone(event.code),
                dwellMs: null,
            };
            activeKeyDown.set(event.code, entry);
            currentKeyBurst.push(entry);
            if (currentKeyBurst.length >= MAX_KEYSTROKE_EVENTS) {
                sealKeyBurst();
            }
        }
    }

    function onKeyUp(event) {
        if (isSensitiveTarget(event.target)) {
            return;
        }
        const now = performance.now();
        lastKeyUpAt = now;
        awaitingTypeToMove = true;

        if (event.code && activeKeyDown.has(event.code)) {
            const entry = activeKeyDown.get(event.code);
            activeKeyDown.delete(event.code);
            const dwell = now - entry.downAt;
            if (dwell >= 0 && dwell <= 5_000) {
                entry.dwellMs = dwell;
                pushBounded(state.dwells, dwell);
                if (event.code === 'Space') {
                    pushBounded(state.spaceDwells, dwell);
                } else if (event.code === 'Enter' || event.code === 'NumpadEnter') {
                    pushBounded(state.enterDwells, dwell);
                } else if (event.code === 'Backspace' || event.code === 'Delete') {
                    pushBounded(state.backspaceDwells, dwell);
                }
            }
        }
    }

    function onPaste(event) {
        if (isSensitiveTarget(event.target)) {
            return;
        }
        trackTrust(event);
        const now = performance.now();
        lastPasteAt = now;
        markActivity(now, 'paste');
        state.pasteCount += 1;
    }

    function onInput(event) {
        if (isSensitiveTarget(event.target)) {
            return;
        }
        trackTrust(event);
        const now = performance.now();
        markActivity(now, 'type');
        state.inputEventCount += 1;
        const recentKey = lastKeyDownAt !== null && now - lastKeyDownAt <= 250;
        const recentPaste = lastPasteAt !== null && now - lastPasteAt <= 250;
        if (!recentKey && !recentPaste) {
            state.syntheticInputCount += 1;
        }
    }

    function onPointerMove(event) {
        const now = performance.now();
        if (now - lastPointerMoveAt < POINTER_THROTTLE_MS) {
            return;
        }
        trackTrust(event);
        lastPointerMoveAt = now;
        if (event.pointerType) {
            state.pointerType = event.pointerType;
        }
        markActivity(now, 'move');

        if (awaitingTypeToMove && lastKeyUpAt !== null) {
            awaitingTypeToMove = false;
            const transitionMs = now - lastKeyUpAt;
            if (transitionMs >= 50 && transitionMs <= 5_000) {
                pushBounded(state.typeToMoveDeltas, transitionMs);
            }
        }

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
                    state.pointerMoveSteps += 1;
                    if (dist <= MICRO_JITTER_PX) {
                        state.microJitterSteps += 1;
                    }
                    const speed = dist / dt;
                    pushBounded(state.pointerSpeeds, speed);

                    let accel = null;
                    if (prevVelocity !== null) {
                        accel = Math.abs(speed - prevVelocity) / dt;
                        pushBounded(state.pointerAccels, accel);
                        if (prevAccel !== null) {
                            pushBounded(state.pointerJerks, Math.abs(accel - prevAccel) / dt);
                        }
                        prevAccel = accel;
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

                    const step = { t: now, dx, dy, dt, speed };
                    recentSteps.push(step);
                    if (recentSteps.length > MAX_TRAJECTORY_POINTS) {
                        recentSteps.shift();
                    }
                    if (pointerHeld && dragSteps.length < MAX_TRAJECTORY_POINTS) {
                        dragSteps.push(step);
                    }
                }
            } else {
                prevVelocity = null;
                prevAccel = null;
                prevAngle = null;
                recentSteps = [];
            }
        }
        lastPointerPoint = pt;
    }

    function onPointerDown(event) {
        trackTrust(event);
        const now = performance.now();
        if (event.pointerType) {
            state.pointerType = event.pointerType;
        }
        markActivity(now, 'click');
        pointerDownAt = now;
        pointerHeld = true;
        dragSteps = [];

        state.pointerDownCount += 1;
        if (typeof event.pressure === 'number' && event.pressure === 0) {
            state.zeroPressureClicks += 1;
        }
        if (!recentSteps.some((step) => now - step.t <= 500)) {
            state.zeroMoveClicks += 1;
        }

        if (lastPointerPoint) {
            const hesitation = now - lastPointerPoint.t;
            if (hesitation >= 0 && hesitation <= 15_000) {
                pushBounded(state.clickHesitations, hesitation);
            }
        }

        const approach = recentSteps.filter((step) => now - step.t <= APPROACH_WINDOW_MS);
        const lateSpeeds = approach.filter((step) => now - step.t <= 300).map((step) => step.speed);
        const earlySpeeds = approach
            .filter((step) => now - step.t > 300 && now - step.t <= 1_000)
            .map((step) => step.speed);
        if (lateSpeeds.length >= 2 && earlySpeeds.length >= 2) {
            const earlyMean = meanOf(earlySpeeds);
            if (earlyMean > 0.01) {
                pushBounded(state.approachDecelRatios, meanOf(lateSpeeds) / earlyMean);
            }
        }

        if (state.trajectories.length < MAX_TRAJECTORIES) {
            const trajectory = buildTrajectory(approach, 'click', state.pointerType);
            if (trajectory) {
                state.trajectories.push(trajectory);
            }
        }
        recentSteps = [];
    }

    function onPointerUp() {
        const now = performance.now();
        state.clickCount += 1;
        pointerHeld = false;
        let hold = 0;
        if (pointerDownAt !== null) {
            hold = now - pointerDownAt;
            pointerDownAt = null;
            if (hold >= 0 && hold <= 5_000) {
                pushBounded(state.clickHolds, hold);
            }
        }
        if (hold >= 120 && dragSteps.length >= 6 && state.trajectories.length < MAX_TRAJECTORIES) {
            const trajectory = buildTrajectory(dragSteps, 'drag', state.pointerType);
            if (trajectory) {
                state.trajectories.push(trajectory);
            }
        }
        dragSteps = [];
    }

    function onScroll(event) {
        trackTrust(event);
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

    function onFocusIn(event) {
        trackTrust(event);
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
            state.focusSwitches > 0 ||
            state.inputEventCount > 0;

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

        sealKeyBurst();

        // Capture one non-click motion burst if the user moved significantly without clicking.
        if (state.trajectories.length === 0 && recentSteps.length >= 12) {
            const trajectory = buildTrajectory(recentSteps, 'burst', state.pointerType);
            if (trajectory) {
                state.trajectories.push(trajectory);
            }
            recentSteps = [];
        }

        const windowMs = Math.max(1, Math.round(now - state.startedAt));
        const tailIdle = now - lastActivityAt;
        const totalIdleMs = state.idleMs + (tailIdle > IDLE_THRESHOLD_MS ? tailIdle : 0);
        const idleRatio = Math.min(1, Math.max(0, totalIdleMs / windowMs));

        const dwellStats = summarize(state.dwells);
        const flightStats = summarize(state.flights);
        const kdkdStats = summarize(state.kdkds);
        const spaceDwellStats = summarize(state.spaceDwells);
        const enterDwellStats = summarize(state.enterDwells);
        const backspaceDwellStats = summarize(state.backspaceDwells);
        const backspaceFlightStats = summarize(state.backspaceFlights);
        const speedStats = summarize(state.pointerSpeeds);
        const accelStats = summarize(state.pointerAccels);
        const jerkStats = summarize(state.pointerJerks);
        const curveStats = summarize(state.pointerCurvatures);
        const decelStats = summarize(state.approachDecelRatios);
        const holdStats = summarize(state.clickHolds);
        const hesitationStats = summarize(state.clickHesitations);
        const scrollStats = summarize(state.scrollSpeeds);
        const typeToMoveStats = summarize(state.typeToMoveDeltas);

        let straightness = 0;
        if (state.firstPoint && state.lastPoint && state.pathLength > 0) {
            const disp = Math.hypot(state.lastPoint.x - state.firstPoint.x, state.lastPoint.y - state.firstPoint.y);
            straightness = Math.min(1, disp / state.pathLength);
        }

        const wall = new Date();
        const payload = {
            actor_label: actorLabel,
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
            kdkd_median: round3(kdkdStats.median),
            kdkd_iqr: round3(kdkdStats.iqr),
            kdkd_p90: round3(kdkdStats.p90),
            key_overlap_ratio: state.keyCount > 0 ? round3(state.overlapCount / state.keyCount) : 0,
            space_dwell_median: round3(spaceDwellStats.median),
            enter_dwell_median: round3(enterDwellStats.median),
            backspace_dwell_median: round3(backspaceDwellStats.median),
            backspace_flight_median: round3(backspaceFlightStats.median),

            pointer_samples: Math.min(65_535, state.pointerSamples),
            pointer_speed_median: round3(speedStats.median),
            pointer_speed_iqr: round3(speedStats.iqr),
            pointer_speed_p90: round3(speedStats.p90),
            pointer_accel_mean: round3(accelStats.mean),
            pointer_accel_std: round3(accelStats.std),
            pointer_curvature_mean: round3(curveStats.mean),
            pointer_straightness: round3(straightness),
            pointer_jerk_mean: round3(jerkStats.mean),
            pointer_micro_jitter_ratio:
                state.pointerMoveSteps > 0 ? round3(state.microJitterSteps / state.pointerMoveSteps) : 0,
            approach_decel_ratio: round3(decelStats.median),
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
            action_deltas_ms: state.actionDeltasMs,
            type_to_move_median: round3(typeToMoveStats.median),
            webdriver_flag: envSignals.webdriver_flag,
            untrusted_event_ratio: state.observedEvents > 0 ? round3(state.untrustedEvents / state.observedEvents) : 0,
            zero_move_click_ratio:
                state.pointerDownCount > 0 ? round3(state.zeroMoveClicks / state.pointerDownCount) : 0,
            synthetic_input_ratio:
                state.inputEventCount > 0 ? round3(state.syntheticInputCount / state.inputEventCount) : 0,
            zero_pressure_click_ratio:
                state.pointerDownCount > 0 ? round3(state.zeroPressureClicks / state.pointerDownCount) : 0,
            languages_count: envSignals.languages_count,
            plugins_count: envSignals.plugins_count,
            hardware_concurrency: envSignals.hardware_concurrency,
            max_touch_points: envSignals.max_touch_points,
            pointer_fine_match: envSignals.pointer_fine_match,
            trajectories: state.trajectories,
            keystroke_sequences: state.keystrokeSequences,
        };

        if (payload.first_action_ms !== null) {
            firstActionReported = true;
        }

        state = createWindowState(now);
        lastActivityAt = now;
        lastActionTransitionAt = now;
        prevVelocity = null;
        prevAccel = null;
        prevAngle = null;

        if (typeof navigator !== 'undefined' && navigator.onLine === false) {
            enqueueOffline(payload);
            return;
        }

        sendPayload(payload, csrfToken, useKeepalive).catch(() => {
            enqueueOffline(payload);
        });
    }

    document.addEventListener('keydown', onKeyDown, true);
    document.addEventListener('keyup', onKeyUp, true);
    document.addEventListener('paste', onPaste, true);
    document.addEventListener('input', onInput, true);
    document.addEventListener('pointermove', onPointerMove, { passive: true });
    document.addEventListener('pointerdown', onPointerDown, { passive: true });
    document.addEventListener('pointerup', onPointerUp, { passive: true });
    window.addEventListener('scroll', onScroll, { passive: true });
    document.addEventListener('focusin', onFocusIn, true);
    window.addEventListener('online', () => {
        void drainOfflineQueue();
    });

    void drainOfflineQueue();
    window.setInterval(() => flush(false), WINDOW_MS);

    document.addEventListener('visibilitychange', () => {
        if (document.visibilityState === 'hidden') {
            flush(true);
        }
    });
    window.addEventListener('pagehide', () => flush(true));
}
