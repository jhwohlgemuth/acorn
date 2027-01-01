// SPDX-License-Identifier: MIT
// One system notification from Oakley. Sends what became of it, 'shown', 'blocked' or 'unsupported', and then 'opened' if someone clicks it.
const [text, [icon, pixelIcon], choice, isNative, asks] = __acornArgs;
const theme = document.querySelector('.workspace')?.dataset.theme;
const isPixel = choice === 'retro' || (choice === 'theme' && ['grid', 'retro'].includes(theme));
if (isNative) {
    const clicked = window.__TAURI__.core.invoke('notify_person', { request: { avatar: isPixel ? 'pixel' : 'smooth', text } });
    // The command answers once the notification is clicked or gone, and right away only when the system does not show it.
    const failed = await Promise.race([clicked.then(() => false, () => true), new Promise((resolve) => setTimeout(resolve, 1500, false))]);
    dioxus.send(failed ? 'unsupported' : 'shown');
    if (await clicked.catch(() => false)) dioxus.send('opened');
} else if (!window.isSecureContext || !('Notification' in window)) {
    dioxus.send('unsupported');
} else if ((asks ? await Notification.requestPermission() : Notification.permission) !== 'granted') {
    dioxus.send('blocked');
} else {
    try {
        const url = new URL(isPixel ? pixelIcon : icon, location.href).href;
        const notice = new Notification('Oakley', { body: text, icon: url, renotify: true, tag: 'acorn-oakley' });
        dioxus.send('shown');
        await new Promise((resolve) => {
            notice.addEventListener('click', () => { window.focus(); notice.close(); dioxus.send('opened'); resolve(); });
            notice.addEventListener('close', resolve);
            notice.addEventListener('error', resolve);
        });
    } catch {
        // Browsers on phones show notifications only through a service worker, which ACORN does not have.
        dioxus.send('unsupported');
    }
}
