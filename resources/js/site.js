// Server-rendered pages: the cg-component runtime (resources/js/cg, synced from the PHP repository).
import './cg-translations.js';
import './cg-linker-actions.js';
// FileDrop boots its own [data-filedrop] containers, also inside fragments the runtime renders.
import './filedrop/index.js';
import { bootBiometrics } from './biometrics.js';
import { boot } from './cg/runtime.js';

function registerServiceWorker() {
    if (!('serviceWorker' in navigator)) {
        return;
    }
    const isSecure =
        window.location.protocol === 'https:' ||
        window.location.hostname === 'localhost' ||
        window.location.hostname === '127.0.0.1';
    if (!isSecure) {
        return;
    }
    window.addEventListener('load', () => {
        navigator.serviceWorker.register('/sw.js', { scope: '/' }).catch(() => {
            // Ignore registration failures in unsupported or restricted contexts.
        });
    });
}

function start() {
    boot();
    bootBiometrics();
    registerServiceWorker();
}

if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', start);
} else {
    start();
}
