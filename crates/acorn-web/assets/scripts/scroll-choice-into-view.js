// SPDX-License-Identifier: MIT
// Several controls can share a label (one per tab panel), so each is laid out and observed.
requestAnimationFrame(() => {
    const bars = [...document.querySelectorAll('.choice-scroll')]
        .filter(element => element.dataset.choiceGroup === __acornArgs);
    for (const bar of bars) {
        const control = bar.parentElement;
        const choices = bar.firstElementChild;
        const pageSize = Number(control.dataset.choicePage) || 3;
        const updateArrows = () => {
            const maxScroll = bar.scrollWidth - bar.clientWidth;
            const [previous, next] = control.querySelectorAll('.choice-arrow');
            previous.disabled = bar.scrollLeft <= 4;
            next.disabled = bar.scrollLeft >= maxScroll - 4;
        };
        const showSelected = () => {
            const selected = choices.querySelector('[aria-pressed="true"]');
            if (selected) {
                const buttons = [...choices.querySelectorAll('button')];
                const index = buttons.indexOf(selected);
                choices.style.setProperty('--choice-offset', `${selected.offsetLeft - buttons[0].offsetLeft}px`);
                choices.style.setProperty('--choice-width', `${selected.clientWidth}px`);
                const firstVisible = control.dataset.overflow === 'true'
                    ? buttons[Math.min(Math.floor(index / pageSize) * pageSize, Math.max(0, buttons.length - pageSize))]
                    : selected;
                bar.scrollLeft = control.dataset.overflow === 'true'
                    ? firstVisible.offsetLeft - buttons[0].offsetLeft
                    : selected.offsetLeft - (bar.clientWidth - selected.clientWidth) / 2;
            }
        };
        const layout = () => {
            const buttons = choices.querySelectorAll('button');
            const mobile = matchMedia('(max-width: 700px)').matches;
            // Mirror app.css: only wide Settings choices get a 52px minimum column.
            const wideSettings = Boolean(control.closest('.tool-settings')) && matchMedia('(min-width: 1200px)').matches;
            const widths = choices.style.getPropertyValue('--choice-columns').match(/[\d.]+px/g) || [];
            const naturalWidth = widths.reduce((total, width) => {
                const size = parseFloat(width);
                return total + (mobile ? Math.max(80, size) : wideSettings ? Math.max(52, size) : size);
            }, 0) + Math.max(0, buttons.length - 1) + 6;
            const overflow = naturalWidth > control.parentElement.clientWidth + 1;
            control.dataset.overflow = String(overflow);
            if (overflow) {
                // Paged bars have no inline padding; leave a 1px gap after each option so the next page
                // starts exactly at the visible edge instead of peeking in.
                choices.style.setProperty('--choice-page-width', `${(bar.clientWidth - pageSize) / pageSize}px`);
            } else {
                choices.style.removeProperty('--choice-page-width');
            }
            showSelected();
            updateArrows();
        };
        if (!bar.dataset.choiceObserved) {
            bar.addEventListener('scroll', updateArrows, { passive: true });
            const observer = new ResizeObserver(layout);
            observer.observe(bar);
            observer.observe(choices);
            bar.dataset.choiceObserved = 'true';
        }
        layout();
    }
});
