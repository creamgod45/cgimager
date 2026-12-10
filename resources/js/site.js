// Server-rendered pages: the cg-component runtime (resources/js/cg, synced from the PHP repository).
import './cg-translations.js';
import './cg-linker-actions.js';
// FileDrop boots its own [data-filedrop] containers, also inside fragments the runtime renders.
import './filedrop/index.js';
import { bootBiometrics } from './biometrics.js';
import { boot } from './cg/runtime.js';

function start() {
    boot();
    bootBiometrics();
}

if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', start);
} else {
    start();
}
