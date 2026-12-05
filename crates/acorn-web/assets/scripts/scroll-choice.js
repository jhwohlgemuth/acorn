// SPDX-License-Identifier: MIT
const [label, direction] = __acornArgs;
const bar = [...document.querySelectorAll('.choice-scroll')]
    .find(element => element.dataset.choiceGroup === label);
if (bar) {
    const buttons = bar.querySelectorAll('.choice-bar button');
    const stride = buttons[1]?.offsetLeft - buttons[0]?.offsetLeft || bar.clientWidth / 3;
    const pageWidth = 3 * stride;
    const page = direction > 0
        ? Math.floor(bar.scrollLeft / pageWidth + 0.02) + 1
        : Math.ceil(bar.scrollLeft / pageWidth - 0.02) - 1;
    bar.scrollTo({
        left: Math.max(0, Math.min(page * pageWidth, bar.scrollWidth - bar.clientWidth)),
        behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'instant' : 'smooth',
    });
}
