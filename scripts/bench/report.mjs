// Turns route benchmark JSON (from routes.mjs) into Markdown tables.
//
//   node scripts/bench/report.mjs benchmarks/data/before.json                  # one run's table
//   node scripts/bench/report.mjs benchmarks/data/before.json benchmarks/data/after.json  # comparison
import { readFileSync } from 'node:fs';

const [beforePath, afterPath] = process.argv.slice(2);
const load = (path) => JSON.parse(readFileSync(path, 'utf8'));

const metrics = [
    ['server', 'Server（HTTP 平均）'],
    ['ttfb', 'TTFB'],
    ['document', '文件下載完成'],
    ['fcp', 'FCP'],
    ['domContentLoaded', 'DOMContentLoaded'],
    ['load', 'Load'],
];

const stats = (values) => {
    const sorted = values.filter((value) => value !== null).sort((a, b) => a - b);
    if (sorted.length === 0) return { mean: null, median: null, min: null, max: null };
    const mean = sorted.reduce((sum, value) => sum + value, 0) / sorted.length;
    const middle = Math.floor(sorted.length / 2);
    const median = sorted.length % 2 ? sorted[middle] : (sorted[middle - 1] + sorted[middle]) / 2;
    return { mean, median, min: sorted[0], max: sorted.at(-1) };
};
const ms = (value) => (value === null ? '-' : value.toFixed(2));

function single(data) {
    const lines = [`### ${data.label}（${data.runs} 次，每次 HTTP 連發 ${data.burst} 次）`, ''];
    for (const [route, samples] of Object.entries(data.results)) {
        lines.push(`#### \`GET ${route}\`（HTTP ${samples[0].status}）`, '');
        lines.push(`| 指標 (ms) | ${samples.map((sample) => `#${sample.run}`).join(' | ')} | 平均 | 中位數 |`);
        lines.push(`|---|${samples.map(() => '---:').join('|')}|---:|---:|`);
        for (const [key, name] of metrics) {
            const values = samples.map((sample) => sample[key]);
            const summary = stats(values);
            lines.push(`| ${name} | ${values.map(ms).join(' | ')} | ${ms(summary.mean)} | ${ms(summary.median)} |`);
        }
        lines.push('');
    }
    return lines.join('\n');
}

function compare(before, after) {
    const lines = [`### 改版前後比較（中位數，${before.label} → ${after.label}）`, ''];
    lines.push('| Route | 指標 | 改版前 (ms) | 改版後 (ms) | 差異 (ms) | 變化 |');
    lines.push('|---|---|---:|---:|---:|---:|');
    for (const route of Object.keys(before.results)) {
        if (!after.results[route]) continue;
        for (const [key, name] of metrics) {
            const old = stats(before.results[route].map((sample) => sample[key])).median;
            const now = stats(after.results[route].map((sample) => sample[key])).median;
            if (old === null || now === null) {
                lines.push(`| \`${route}\` | ${name} | ${ms(old)} | ${ms(now)} | - | - |`);
                continue;
            }
            const change = ((now - old) / old) * 100;
            lines.push(
                `| \`${route}\` | ${name} | ${ms(old)} | ${ms(now)} | ${ms(now - old)} | ${change > 0 ? '+' : ''}${change.toFixed(1)}% |`,
            );
        }
    }
    return lines.join('\n');
}

console.log(afterPath ? compare(load(beforePath), load(afterPath)) : single(load(beforePath)));
