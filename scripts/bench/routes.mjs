// Route benchmark: loads every GET route in Chromium with Playwright and records, per run,
// the browser's Navigation/Paint timings plus the mean of a burst of plain HTTP requests
// (server render time without the browser).
//
//   node scripts/bench/routes.mjs --base http://localhost:8000 --label before --out benchmarks/data/before.json
//
// Options: --runs 10 (standard), --burst 20, --routes /,/components (measured as a guest),
// --login (sign in through /runtime/login first and measure --routes signed in; the demo login
// only exists with APP_DEBUG=true), or --auth-routes /dashboard with --login-url /login,
// --email and --password (and --register-url /register to create that user when it can't sign
// in yet) to measure those routes signed in through the application's own login form.
import { createRequire } from 'node:module';
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';
import { performance } from 'node:perf_hooks';

const require = createRequire(import.meta.url);
const { chromium } = require('playwright');

const args = Object.fromEntries(
    process.argv.slice(2).reduce((pairs, arg, index, all) => {
        if (!arg.startsWith('--')) return pairs;
        const next = all[index + 1];
        pairs.push([arg.slice(2), next && !next.startsWith('--') ? next : true]);
        return pairs;
    }, []),
);

const base = (args.base ?? 'http://localhost:8000').replace(/\/$/, '');
const runs = Number(args.runs ?? 10);
const burst = Number(args.burst ?? 20);
const label = args.label ?? 'run';
const out = args.out ?? `benchmarks/data/${label}.json`;
const routes = (args.routes ?? '/,/components,/runtime,/files').split(',');

const authRoutes = args['auth-routes'] ? args['auth-routes'].split(',') : [];

const browser = await chromium.launch();
const guest = await browser.newContext();

async function demoLogin(context) {
    const page = await context.newPage();
    await page.goto(`${base}/runtime`);
    await page
        .locator('form[action="/runtime/login"] button, form[action="/runtime/login"] [type=submit]')
        .first()
        .click();
    await page.waitForLoadState('load');
    await page.close();
}

async function submit(page, url, fields) {
    await page.goto(`${base}${url}`);
    for (const [name, value] of Object.entries(fields)) {
        await page.locator(`[name="${name}"]`).first().fill(value);
    }
    await Promise.all([page.waitForNavigation(), page.locator('form [type=submit]').first().click()]);
    return !new URL(page.url()).pathname.startsWith(url);
}

async function formLogin(context) {
    const page = await context.newPage();
    const credentials = { email: args.email, password: args.password };
    let signedIn = await submit(page, args['login-url'], credentials);
    if (!signedIn && args['register-url']) {
        signedIn = await submit(page, args['register-url'], {
            username: 'bench',
            ...credentials,
            password_confirmation: args.password,
        });
    }
    await page.close();
    if (!signedIn) throw new Error(`could not sign in through ${args['login-url']}`);
}

async function browserRun(context, route) {
    const page = await context.newPage();
    const response = await page.goto(`${base}${route}`, { waitUntil: 'load' });
    const timing = await page.evaluate(() => {
        const [nav] = performance.getEntriesByType('navigation');
        const fcp = performance.getEntriesByName('first-contentful-paint')[0];
        return {
            ttfb: nav.responseStart - nav.requestStart,
            document: nav.responseEnd - nav.startTime,
            domContentLoaded: nav.domContentLoadedEventEnd - nav.startTime,
            load: nav.loadEventEnd - nav.startTime,
            fcp: fcp ? fcp.startTime : null,
            bytes: nav.transferSize,
        };
    });
    await page.close();
    return { status: response.status(), ...timing };
}

async function serverBurst(context, route) {
    const times = [];
    for (let i = 0; i < burst; i++) {
        const start = performance.now();
        const response = await context.request.get(`${base}${route}`);
        await response.body();
        times.push(performance.now() - start);
    }
    return times.reduce((sum, time) => sum + time, 0) / times.length;
}

async function measure(context, route) {
    await browserRun(context, route);
    await serverBurst(context, route);

    const samples = [];
    for (let run = 1; run <= runs; run++) {
        const timing = await browserRun(context, route);
        const server = await serverBurst(context, route);
        samples.push({ run, ...timing, server });
        console.log(
            `${label} ${route} #${run}: status ${timing.status} ttfb ${timing.ttfb.toFixed(2)}ms load ${timing.load.toFixed(2)}ms server ${server.toFixed(2)}ms`,
        );
    }
    return samples;
}

if (args.login) await demoLogin(guest);

const results = {};
for (const route of routes) {
    results[route] = await measure(guest, route);
}
if (authRoutes.length > 0) {
    const signedIn = await browser.newContext();
    await formLogin(signedIn);
    for (const route of authRoutes) {
        results[route] = await measure(signedIn, route);
    }
}

await browser.close();

mkdirSync(dirname(out), { recursive: true });
writeFileSync(
    out,
    `${JSON.stringify({ label, base, runs, burst, recordedAt: new Date().toISOString(), results }, null, 2)}\n`,
);
console.log(`wrote ${out}`);
