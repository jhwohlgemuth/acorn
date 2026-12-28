(() => {
    const current = carousel => {
        const track = carousel.querySelector(".carousel-track");
        return track?.clientWidth ? Math.round(track.scrollLeft / track.clientWidth) : 0;
    };
    const update = carousel => {
        const slides = carousel.querySelectorAll(".carousel-slide");
        const index = Math.max(0, Math.min(current(carousel), slides.length - 1));
        const previous = carousel.querySelector('[data-carousel-action="previous"]');
        const next = carousel.querySelector('[data-carousel-action="next"]');
        const count = carousel.querySelector(".carousel-count");
        if (previous) previous.disabled = index === 0;
        if (next) next.disabled = index === slides.length - 1;
        if (count) count.textContent = `${index + 1} / ${slides.length}`;
    };
    const step = (carousel, direction) => {
        const track = carousel?.querySelector(".carousel-track");
        if (!track) return;
        track.scrollTo({ left: (current(carousel) + direction) * track.clientWidth, behavior: "smooth" });
    };
    const within = id => document.getElementById(id)?.querySelector("[data-carousel]");
    window.acornCarousel = {
        // Index of the slide the carousel inside element `id` shows; 0 when there is none.
        index(id) {
            const carousel = within(id);
            return carousel ? current(carousel) : 0;
        },
        // Jump the carousel inside element `id` to slide `index`, then refresh its buttons and count. A carousel that
        // was just added may not be on the page or laid out yet, so this retries on the next frames until it has a width.
        show(id, index, attempts = 30) {
            const carousel = within(id);
            const track = carousel?.querySelector(".carousel-track");
            if (!track?.clientWidth) {
                if (attempts > 0) requestAnimationFrame(() => window.acornCarousel.show(id, index, attempts - 1));
                return;
            }
            track.scrollTo({ left: index * track.clientWidth, behavior: "instant" });
            update(carousel);
        },
    };
    // The shape of a full-screen picture, which its styles scale up to the window.
    document.addEventListener("load", event => {
        const { naturalWidth, naturalHeight } = event.target;
        if (event.target.classList?.contains("slideshow-image") && naturalWidth && naturalHeight) event.target.style.setProperty("--image-ratio", naturalWidth / naturalHeight);
    }, true);
    document.addEventListener("click", event => {
        // The space around a full-screen slide belongs to the carousel, but closes the slideshow as its backdrop does.
        if (event.target.matches?.(".slideshow-stage, .slideshow .carousel-slide")) event.target.closest(".slideshow").querySelector(".slideshow-backdrop").click();
        const button = event.target.closest?.("[data-carousel-action]");
        if (!button) return;
        step(button.closest("[data-carousel]"), button.dataset.carouselAction === "next" ? 1 : -1);
    });
    // Inside an element marked data-carousel-keys, the left and right arrows step its carousel.
    document.addEventListener("keydown", event => {
        const direction = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
        const scope = direction && event.target.closest?.("[data-carousel-keys]");
        if (!scope || event.target.closest("input, textarea, select, [contenteditable]")) return;
        event.preventDefault();
        step(scope.querySelector("[data-carousel]"), direction);
    });
    document.addEventListener("scroll", event => {
        if (event.target.classList?.contains("carousel-track")) update(event.target.closest("[data-carousel]"));
    }, true);
})();
