// SPDX-License-Identifier: MIT
if (!window.acornMap) {
    await new Promise(resolve => window.addEventListener('acorn-effects-ready', resolve, { once: true }));
}
const [module, css] = __acornArgs;
const devModule = module.startsWith('http://127.0.0.1:8083/') ? new URL(module) : null;
if (devModule && !['127.0.0.1', 'localhost'].includes(location.hostname)) devModule.hostname = location.hostname;
await window.acornMap.connect(devModule?.href ?? module, css, event => dioxus.send(event));
await dioxus.recv();
