import tailwindcss from '@tailwindcss/vite';
import laravel from 'laravel-vite-plugin';
import { fileURLToPath } from 'node:url';
import { defineConfig, lazyPlugins } from 'vite-plus';

const root = fileURLToPath(new URL('.', import.meta.url));

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**', 'resources/js/cg/**', 'wiki/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        // Verbatim copies from the PHP repository (scripts/sync-php-assets.py)...
        ignorePatterns: [
            '**/*.md',
            'resources/views/**',
            'resources/css/cg-component.css',
            'resources/js/cg/**',
            'resources/js/cg-lang.json',
            'wiki/**',
            'crates/*/tests/fixtures/**',
        ],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: ['resources/css/site.css', 'resources/js/site.js'],
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: 'cgimager.test',
        }),
        tailwindcss(),
    ]),
    server: {
        host: 'cgimager.test',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        // Anchored to the project root: a bare '**/storage/**' also matches parent folders named storage.
        watch: { ignored: [`${root}storage/**`, `${root}target/**`] },
    },
});
