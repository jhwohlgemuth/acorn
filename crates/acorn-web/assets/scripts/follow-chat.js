// SPDX-License-Identifier: MIT
// Keep the newest entry of Oakley's chat in view until the person scrolls up. A reply taller than the chat shows from its start.
const [isForced] = __acornArgs;
requestAnimationFrame(() => {
    const body = document.getElementById("oakley-conversation");
    if (!body) return;
    const end = () => body.scrollHeight - body.clientHeight;
    const follow = () => {
        const newest = body.querySelector(".oakley-chat-transcript > :is(.oakley-turn):last-of-type");
        const last = newest?.dataset.speaker === "oakley" ? newest : null;
        const start = last ? last.getBoundingClientRect().top - body.getBoundingClientRect().top + body.scrollTop - 12 : end();
        body.dataset.at = String(Math.round(Math.min(start, end())));
        body.scrollTo({ top: Number(body.dataset.at) });
    };
    if (!body.dataset.ready) {
        body.dataset.ready = "true";
        // Scrolling up stops following; coming back to the end, or a new message, starts it again.
        body.addEventListener("wheel", (event) => { if (event.deltaY < 0) body.dataset.away = "true"; }, { passive: true });
        body.addEventListener("scroll", () => {
            const isBack = end() - body.scrollTop < 24;
            if (isBack) delete body.dataset.away;
            else if (body.scrollTop < Number(body.dataset.at ?? 0) - 24) body.dataset.away = "true";
        }, { passive: true });
        // Diagrams and highlighted code change the height after they are drawn.
        new ResizeObserver(() => { if (!body.dataset.away) follow(); }).observe(body.querySelector(".oakley-chat-transcript"));
    }
    if (isForced) delete body.dataset.away;
    if (!body.dataset.away) follow();
});
return null;
