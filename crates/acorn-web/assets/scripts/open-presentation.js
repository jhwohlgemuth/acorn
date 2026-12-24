// SPDX-License-Identifier: MIT
// Show the presentation dialog. Escape reaches the browser as `cancel` when focus is outside the dialog's fields, so it is
// passed on as the key the dialog already handles; otherwise the browser would hide the dialog without telling the app.
const dialog = document.getElementById('presentation-dialog');
if (dialog && !dialog.open) {
    dialog.addEventListener('cancel', (event) => {
        if (event.target !== dialog) return;
        event.preventDefault();
        dialog.dispatchEvent(new KeyboardEvent('keydown', { bubbles: true, cancelable: true, key: 'Escape' }));
    });
    dialog.showModal();
}
