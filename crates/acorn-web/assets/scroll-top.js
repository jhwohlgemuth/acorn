// "Scroll to top" buttons for scrolling details panels. Each `.scroll-top` button sits last inside the element that
// scrolls; it is shown once that element has scrolled down, and clicking it scrolls back to the top and focuses the panel.
(() => {
    const threshold = 240;
    const button = scroller => scroller?.querySelector?.(":scope > .scroll-top");
    document.addEventListener("scroll", event => {
        const target = button(event.target);
        if (target) target.dataset.shown = String(event.target.scrollTop > threshold);
    }, true);
    document.addEventListener("click", event => {
        const target = event.target.closest?.(".scroll-top");
        const scroller = target?.parentElement;
        if (!scroller) return;
        const smooth = !matchMedia("(prefers-reduced-motion: reduce)").matches;
        scroller.scrollTo({ top: 0, behavior: smooth ? "smooth" : "instant" });
        // The button hides at the top, so focus moves to the panel instead of being lost.
        if (!scroller.hasAttribute("tabindex")) scroller.setAttribute("tabindex", "-1");
        scroller.focus({ preventScroll: true });
    });
})();
