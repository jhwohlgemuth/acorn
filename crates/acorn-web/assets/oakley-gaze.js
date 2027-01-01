// Where Oakley looks while its chat is open: at a starter question that someone points at, at the message box for as long as it has focus, at what the person does
// elsewhere there, at what has just come, and otherwise at one part after another. Sets `data-oakley-look` on the dock to one of eight directions; the avatar's drawings do the rest.
(() => {
    const directions = ["right", "bottom-right", "bottom", "bottom-left", "left", "top-left", "top", "top-right"];
    const parts = [
        ".oakley-chat-title h2", ".oakley-chat-controls button", ".oakley-starters button", ".oakley-chat-transcript > :last-child",
        ".oakley-consent button", ".oakley-card", "#oakley-message", ".oakley-chat-composer button",
    ];
    const news = ".oakley-chat-transcript > *, .oakley-question, .oakley-draft, [role=alert]";
    const still = window.matchMedia("(prefers-reduced-motion: reduce)");
    let timer;
    let observer;
    const openDock = () => document.querySelector(".oakley-dock[data-open=true]");
    const centre = (element) => {
        const { height, left, top, width } = element.getBoundingClientRect();
        return { x: left + width / 2, y: top + height / 2 };
    };
    const directionTo = (from, to) => directions[(Math.round(Math.atan2(to.y - from.y, to.x - from.x) / (Math.PI / 4)) + 8) % 8];
    const oneOf = (values) => values[Math.floor(Math.random() * values.length)];
    // One of the points, in another direction than the present one if there is any. Each direction is as likely as the next, however many points lie that way:
    // from the top dock, only the title is up and to the left, and nearly everything else is to the right.
    const pick = (eyes, points, present) => {
        const ways = [...new Set(points.map((point) => directionTo(eyes, point)))];
        const others = ways.filter((way) => way !== present);
        const way = oneOf(others.length ? others : ways);
        return oneOf(points.filter((point) => directionTo(eyes, point) === way));
    };
    const isShown = (element) => {
        const { bottom, height, right, top, width } = element.getBoundingClientRect();
        const { x, y } = centre(element);
        return height > 0 && width > 0 && bottom > 0 && right > 0 && top < innerHeight && x < innerWidth && y > 0 && y < innerHeight;
    };
    const later = (ms, step) => { clearTimeout(timer); timer = setTimeout(step, ms); };
    const between = (least, most) => least + Math.random() * (most - least);
    // Look at a point of the window, or ahead without one.
    const look = (point) => {
        const dock = openDock();
        if (!dock) return;
        const eyes = centre(dock.querySelector(".oakley-launcher"));
        if (point && !still.matches && dock.dataset.oakleyState !== "sleeping") dock.dataset.oakleyLook = directionTo(eyes, point);
        else delete dock.dataset.oakleyLook;
        delete dock.dataset.oakleyCurious;
    };
    const messageBox = () => (document.activeElement?.id === "oakley-message" ? document.activeElement : null);
    // Between glances, Oakley looks at the message box while it has focus, and ahead otherwise. Every key typed there starts the wait again.
    const rest = () => {
        const box = messageBox();
        look(box && centre(box));
        later(box ? between(8000, 14000) : between(1600, 4200), wander);
    };
    // A glance at some part of the chat, now and then at the page beside it, and often on to another part before it rests again.
    const wander = () => {
        const dock = openDock();
        if (!dock) return;
        const eyes = centre(dock.querySelector(".oakley-launcher"));
        const page = Math.random() < 0.15 ? [...document.querySelectorAll("main h1")] : [];
        const shown = (page.length ? page : [...dock.querySelectorAll(parts.join())]).filter(isShown).map(centre);
        look(pick(eyes, shown, dock.dataset.oakleyLook));
        if (messageBox()) later(between(700, 1200), rest);
        else later(between(900, 2200), Math.random() < 0.4 ? wander : rest);
    };
    // What the person does and what comes in goes before glancing around.
    const attend = (point, ms) => { look(point); later(ms, rest); };
    // Lean toward a starter question with wide eyes, for as long as the pointer or the keyboard is on it.
    const wonder = (question) => {
        const dock = openDock();
        look(centre(question));
        if (dock.dataset.oakleyLook) dock.dataset.oakleyCurious = "";
        later(1500, () => (openDock() && question.isConnected && question.matches(":hover, :focus-visible") ? wonder(question) : rest()));
    };
    const inChat = (target) => openDock() && target instanceof Element && target.closest("#oakley-chat");
    const questionAt = (target) => (inChat(target) ? target.closest(".oakley-starters button:enabled") : null);
    document.addEventListener("pointermove", (event) => {
        const question = questionAt(event.target);
        if (question) wonder(question);
        else {
            if (openDock()?.hasAttribute("data-oakley-curious")) rest();
            if (inChat(event.target) && !messageBox()) attend({ x: event.clientX, y: event.clientY }, 1400);
        }
    }, { passive: true });
    document.addEventListener("focusin", (event) => {
        const question = questionAt(event.target);
        if (question?.matches(":focus-visible")) wonder(question);
        else if (inChat(event.target) && !messageBox()) attend(centre(event.target), 2000);
    });
    for (const kind of ["focusin", "focusout", "input"]) document.addEventListener(kind, (event) => { if (inChat(event.target) && event.target.id === "oakley-message") rest(); });
    const follow = (isOpen) => {
        clearTimeout(timer);
        observer?.disconnect();
        for (const name of ["data-oakley-look", "data-oakley-curious"]) document.querySelector(".oakley-dock")?.removeAttribute(name);
        const chat = document.getElementById("oakley-chat");
        if (!isOpen || !chat) return;
        observer = new MutationObserver((changes) => {
            const added = changes.flatMap(({ addedNodes }) => [...addedNodes]).filter((node) => node instanceof Element)
                .flatMap((node) => [node, ...node.querySelectorAll(news)]).filter((node) => node.matches(news)).at(-1);
            // The chat first scrolls to what came.
            if (added) requestAnimationFrame(() => attend(centre(added), 2600));
        });
        observer.observe(chat, { childList: true, subtree: true });
        rest();
    };
    window.acornOakleyGaze = { directionTo, follow, pick };
    window.dispatchEvent(new Event("acorn-oakley-gaze-ready"));
})();
