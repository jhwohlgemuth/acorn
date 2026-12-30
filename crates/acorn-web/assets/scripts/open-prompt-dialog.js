// SPDX-License-Identifier: MIT
// Show the dialog `id` and focus its element `focus`, selecting a field's text. Android's back gesture, and Escape outside
// the dialog's fields, reach the browser as `cancel`, so that is passed on as the key the dialog already handles; otherwise
// the browser would hide the dialog without telling the app.
const [id, focus] = __acornArgs;
const dialog = document.getElementById(id);
if (dialog && !dialog.open) {
    dialog.addEventListener('cancel', (event) => {
        if (event.target !== dialog) return;
        event.preventDefault();
        dialog.dispatchEvent(new KeyboardEvent('keydown', { bubbles: true, cancelable: true, key: 'Escape' }));
    });
    dialog.showModal();
}
const first = document.getElementById(focus);
first?.focus();
first?.select?.();
