// SPDX-License-Identifier: MIT
const [label, direction] = __acornArgs;
// Controls in hidden tab panels share the label; scroll the one on screen.
const matches = [...document.querySelectorAll('.choice-scroll')]
    .filter(element => element.dataset.choiceGroup === label);
const bar = matches.find(element => element.offsetParent !== null) || matches[0];
if (bar) {
    const pageSize = Number(bar.parentElement.dataset.choicePage) || 3;
    const [first, second] = bar.querySelectorAll('.choice-bar button');
    // Fractional page widths make rounded offsetLeft values drift by a pixel per page.
    const stride = first && second
        ? second.getBoundingClientRect().left - first.getBoundingClientRect().left
        : bar.clientWidth / pageSize;
    const pageWidth = pageSize * stride;
    const page = direction > 0
        ? Math.floor(bar.scrollLeft / pageWidth + 0.02) + 1
        : Math.ceil(bar.scrollLeft / pageWidth - 0.02) - 1;
    bar.scrollTo({
        left: Math.max(0, Math.min(page * pageWidth, bar.scrollWidth - bar.clientWidth)),
        behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'instant' : 'smooth',
    });
}
