// SPDX-License-Identifier: MIT
// Start RevealJS with the deck's settings, its built-in plugins and the plugins its extension files define. A plugin that
// fails, or takes over 3 seconds to start, is reported in the console and never keeps the slides from showing.
((settings, builtin, named) => {
    const guard = (plugin) => {
        const start = plugin.init;
        const failed = (error) => console.error(`The plugin ${plugin.id} did not start`, error);
        plugin.init = (deck) => {
            const late = new Promise((_, reject) => setTimeout(reject, 3000, new Error("It took over 3 seconds")));
            try { return Promise.race([start.call(plugin, deck), late]).catch(failed); } catch (error) { return failed(error); }
        };
        return plugin;
    };
    const made = ([name, value]) => {
        try { return typeof value === "function" ? value() : value; } catch (error) { return console.error(`${name} is not a RevealJS plugin`, error); }
    };
    // Without names, a new global is a plugin when it has `init`, or is a function called like one: `RevealMenu`, or a
    // capitalized one that takes nothing, such as `CopyCode`.
    const maker = (name, value) => /^Reveal|Plugin$/.test(name) || (/^[A-Z]/.test(name) && !value.length && !/^class\b/.test(String(value)));
    const likely = ([name, value]) => (typeof value === "function" ? maker(name, value) : typeof value?.init === "function");
    const before = window.deckGlobals;
    // An added file may bring its own copy of a built-in plugin, which then starts in the built-in one's place.
    const own = ([name, value]) => before && window.deckBuiltin.get(name) !== value;
    const usable = (plugin) => typeof plugin?.init === "function" && plugin.id;
    const base = builtin.map((entry) => {
        const plugin = own(entry) && made(entry);
        return usable(plugin) ? guard(plugin) : own(entry) ? window.deckBuiltin.get(entry[0]) : entry[1];
    });
    const other = ([name]) => !builtin.some(([known]) => known === name);
    const found = before ? Object.getOwnPropertyNames(window).filter((name) => !before.has(name)).map((name) => [name, window[name]]) : [];
    const extra = (named.length ? named : found.filter(likely)).filter(other).map(made).filter(usable).map(guard);
    if (before && !extra.length && !builtin.some(own)) console.warn("No RevealJS plugin was found in the added files");
    // The added styles are already in this file. A plugin that also asks for its style sheet, and waits for it, may go on.
    const styled = (link) => link.nodeName === "LINK" && link.rel === "stylesheet";
    const answer = (changes) => changes.flatMap(({ addedNodes }) => [...addedNodes]).filter(styled).forEach((link) => link.dispatchEvent(new Event("load")));
    if (before) new MutationObserver(answer).observe(document.head, { childList: true });
    // Slides take the shape of the screen, from 4:3 to a little over 2:1, so no bars are left beside or below them. Every
    // shape is at least 1280 by 720, which their content was arranged for. Printed and scrolled slides keep that size.
    const fixed = settings.view || /[?&](print-pdf|view=)/.test(location.search);
    // The bar of topics takes a strip above the slides.
    const room = () => innerHeight - (builtin.some(([name]) => name === "Simplemenu") ? 36 : 0);
    // The speaker window shows slides in the shape of the presenter's screen, so both have the same slides.
    let presented = null;
    const receiver = /receiver/i.test(location.search);
    const shape = () => {
        const [width, height] = [Math.min(innerWidth, room() * 2.2), Math.min(room(), innerWidth * 0.75)];
        // RevealJS rounds how much it enlarges slides to hundredths, so their size is what fills the screen at such a step.
        const scale = Math.min(Math.max(Math.floor(Math.min(width / 1280, height / 720) * 100 + 0.001) / 100, 0.2), settings.maxScale);
        const still = fixed || innerWidth <= (settings.scrollActivationWidth ?? 435);
        const size = presented ?? (still ? { height: 720, width: 1280 } : { height: Math.round(height / scale), width: Math.round(width / scale) });
        Object.entries(size).forEach(([side, length]) => document.documentElement.style.setProperty(`--deck-${side}`, `${length}px`));
        return size;
    };
    // This runs before RevealJS's own listener, which then lays the slides out at the new size.
    addEventListener("resize", () => { Object.assign(Reveal.getConfig(), shape()); flow(); }, true);
    // Steps show one at a time, so ones that take several slides as a list share one, and its title names the step that is
    // shown. Printed slides, and ones without the plugin, keep the whole list.
    const stepped = !(settings.view === "print" || /[?&](print-pdf|view=print)/.test(location.search)) && builtin.some(([name]) => name === "RevealSequence");
    if (stepped) document.querySelectorAll("section[data-more-steps]").forEach((more) => {
        more.previousElementSibling.querySelector(".sequence").append(...more.querySelectorAll(".step"));
        more.remove();
    });
    const stepSlides = stepped ? [...document.querySelectorAll("section:has(> .panels .sequence)")] : [];
    const listTitles = new Map(stepSlides.map((slide) => [slide, slide.querySelector("header :is(h1, h2)").textContent]));
    const entitle = (slide, measure) => {
        if (!listTitles.has(slide)) return;
        const header = slide.querySelector(":scope > header");
        const steps = [...slide.querySelectorAll(".sequence > .step")];
        const heading = header.querySelector("h1, h2");
        const state = header.querySelector(".step-state") ?? header.appendChild(Object.assign(document.createElement("p"), { className: "subtitle step-state" }));
        const show = (step) => {
            const name = step.querySelector(".t");
            header.className = step.dataset.size;
            heading.textContent = name.firstChild.data.trim();
            state.textContent = name.querySelector(".state").textContent;
            return header.offsetHeight;
        };
        // Every step has the same title size and room, so nothing moves from one to the next.
        if (measure) {
            const sizes = steps.map((step) => (show(step), lineSize(heading)));
            heading.style.fontSize = `${Math.min(...sizes)}px`;
            header.style.minHeight = "";
            header.style.minHeight = `${Math.max(...steps.map(show))}px`;
        }
        show(steps[slide.querySelectorAll(".seq-f.visible").length] ?? steps[0]);
    };
    const enlist = () => listTitles.forEach((title, slide) => {
        slide.querySelector("header :is(h1, h2)").textContent = title;
        slide.querySelector(".step-state")?.remove();
    });
    // Lists and tables are divided for slides of 1280 by 720. A taller or wider screen has room for more of their items, so
    // these move up from the slides that go on with them, and slides that are left without any are taken out.
    const holder = (slide) => slide.querySelector(".panels :is(tbody, ol, ul, .sequence)");
    const numbered = / \((\d+) of (\d+)\)$/;
    const groups = () => {
        const found = [...document.querySelectorAll(".slides section:not([data-more], [data-more-steps])")].map((slide) => {
            const slides = [slide];
            while (slides.at(-1).nextElementSibling?.matches("[data-more], [data-more-steps]")) slides.push(slides.at(-1).nextElementSibling);
            return slides;
        });
        const heading = (slide) => slide.querySelector("header :is(h1, h2)").firstChild;
        // Slides of other content can have a part in the same numbers, which then stay as they are.
        const whole = (slides) => slides.length > 1 && slides.every((slide, index) => {
            const [, place, count] = heading(slide).data.match(numbered) ?? [];
            return holder(slide) && Number(place) === index + 1 && Number(count) === slides.length;
        });
        return found.filter(whole).map((slides) => {
            const parts = slides.map((slide) => [...holder(slide).children]);
            const arranged = parts.map((_, index) => parts.slice(0, index + 1).flat().length);
            return { arranged, ends: arranged, first: holder(slides[0]).start, headings: slides.map(heading), items: parts.flat(), slides, title: heading(slides[0]).data.replace(numbered, "") };
        });
    };
    const inside = (box) => box.scrollHeight <= box.clientHeight + 1 && box.scrollWidth <= box.clientWidth + 1;
    const regions = (panels) => [panels, ...panels.querySelectorAll(".column, .panel, pre, .math.display")];
    // Where each slide ends when it takes every item it has room for, in type that is `less` pixels smaller than usual. An
    // unseen copy of each slide is measured, because RevealJS lays out only the slides near the one that is shown.
    const filled = ({ arranged, items, slides }, less, width) => {
        const ends = [];
        while ((ends.at(-1) ?? 0) < items.length) {
            const [start, copy] = [ends.at(-1) ?? 0, slides[ends.length].cloneNode(true)];
            const [body, panels] = [holder(copy), copy.querySelector(".panels")];
            copy.removeAttribute("hidden");
            copy.querySelectorAll("[style]").forEach((node) => node.closest("header, .panels") && ["font-size", "min-height", "padding-inline-end"].forEach((name) => node.style.removeProperty(name)));
            Object.assign(copy.style, { display: "flex", visibility: "hidden", width: `${width}px` });
            document.querySelector(".slides").append(copy);
            const size = parseFloat(getComputedStyle(panels).fontSize) - less;
            panels.style.fontSize = `${size}px`;
            const fits = (end) => {
                body.replaceChildren(...items.slice(start, end).map((item) => item.cloneNode(true)));
                return regions(panels).every(inside) && (!less || [...body.querySelectorAll("*")].every((node) => parseFloat(getComputedStyle(node).fontSize) >= 15));
            };
            // Every slide reaches at least as far as it was arranged to, and has an item of its own.
            let [least, most] = [Math.max(arranged[ends.length], start + 1), items.length];
            while (least < most) {
                const middle = Math.ceil((least + most) / 2);
                if (fits(middle)) least = middle;
                else most = middle - 1;
            }
            copy.remove();
            ends.push(least);
        }
        return ends;
    };
    const divide = (group, ends) => {
        const { first, headings, items, slides, title } = group;
        slides.forEach((slide, index) => {
            const start = ends[index - 1] ?? 0;
            const body = holder(slide);
            if (index >= ends.length) return slide.remove();
            if (index && !slide.isConnected) slides[index - 1].after(slide);
            body.append(...items.slice(start, ends[index]));
            if (body.localName === "ol" && !body.matches(".references")) body.start = first + start;
            headings[index].data = ends.length > 1 ? `${title} (${index + 1} of ${ends.length})` : title;
            // Slide menus read a title as HTML.
            slide.dataset.menuTitle = Object.assign(document.createElement("i"), { textContent: headings[index].data }).innerHTML;
        });
        group.ends = ends;
    };
    // The menu lists the slides once, when it is made, so its entries follow the slides that are there.
    const entries = new Map();
    const relist = () => {
        const list = document.querySelector(".slide-menu-items");
        if (!list) return;
        const slides = Reveal.getSlides();
        const items = [...list.children];
        const style = typeof settings.menu?.numbers === "string" ? settings.menu.numbers : settings.slideNumber;
        const place = (index, h, v) => ({ c: `${index + 1}`, "c/t": `${index + 1}/${slides.length}` })[style] ?? [h, v].filter((part) => part !== undefined).map((part) => part + 1).join(style === "h/v" ? "/" : ".");
        if (!entries.size) slides.forEach((slide, index) => entries.set(slide, items[index]));
        const made = (slide) => {
            const item = items[0].cloneNode(true);
            item.className = "slide-menu-item-vertical";
            item.onclick = items[0].onclick;
            item.addEventListener("mouseenter", () => list.querySelectorAll("li").forEach((other) => other.classList.toggle("selected", other === item)));
            entries.set(slide, item);
            return item;
        };
        list.replaceChildren(...slides.map((slide, index) => {
            const item = entries.get(slide) ?? made(slide);
            const { h, v } = Reveal.getIndices(slide);
            const number = item.querySelector(".slide-menu-item-number");
            const current = slide === Reveal.getCurrentSlide();
            Object.assign(item.dataset, { item: index, slideH: h, slideV: v ?? 0 });
            if (slide.dataset.menuTitle) item.querySelector(".slide-menu-item-title").innerHTML = slide.dataset.menuTitle;
            if (number) number.textContent = `${place(index, h, v)}. `;
            item.classList.toggle("active", current);
            return item;
        }));
    };
    let flowing = [];
    const flow = (arranged) => {
        const running = window.Reveal.isReady?.();
        if (fixed || (running && Reveal.isScrollView())) return;
        // Leaving the scrolling view makes every slide anew.
        if (!flowing.length || flowing.some(({ slides }) => !slides[0].isConnected)) flowing = groups();
        const still = arranged || (!presented && innerWidth <= (settings.scrollActivationWidth ?? 435));
        const width = parseFloat(document.documentElement.style.getPropertyValue("--deck-width"));
        // Slightly smaller type is worth a slide less.
        const best = (group) => [0, 1, 2].reduce((ends, less) => {
            const other = ends?.length === 1 ? ends : filled(group, less, width);
            return !ends || other.length < ends.length ? other : ends;
        }, null);
        const changed = flowing.map((group) => [group, still ? group.arranged : best(group)]).filter(([group, ends]) => `${ends}` !== `${group.ends}`);
        if (!changed.length) return;
        const [current, step] = running ? [Reveal.getCurrentSlide(), Reveal.getIndices().f] : [];
        changed.forEach(([group, ends]) => divide(group, ends));
        if (!running || arranged) return;
        const { slides = [] } = flowing.find(({ slides }) => slides.includes(current)) ?? {};
        const { h, v } = Reveal.getIndices(current.isConnected ? current : slides.findLast((slide) => slide.isConnected));
        Reveal.sync();
        Reveal.slide(h, v, step);
        relist();
        // The dots for the slides below a topic are made again only when the slide is another than the last one reported.
        const shown = Reveal.getCurrentSlide();
        const other = Reveal.getSlides().find((slide) => slide !== shown) ?? shown;
        [other, shown].forEach((currentSlide) => Reveal.dispatchEvent({ type: "slidechanged-h", data: { currentSlide, indexh: h, indexv: v, previousSlide: null } }));
    };
    // This starts after the other plugins, which can change the height of the text, and before the first slide is shown.
    const fill = {
        id: "fill",
        init: (deck) => {
            const { getState, setState } = deck;
            deck.getState = () => ({ ...getState(), shape: { height: deck.getConfig().height, width: deck.getConfig().width } });
            deck.setState = (state) => {
                if (receiver && state?.shape && `${Object.values(state.shape)}` !== `${Object.values(presented ?? {})}`) {
                    presented = { height: state.shape.height, width: state.shape.width };
                    Object.assign(deck.getConfig(), shape());
                    flow();
                    deck.layout();
                }
                return setState(state);
            };
            flow();
        },
    };
    // The size of the text on a slide is an estimate that always fits. Once a slide is shown, its text grows to fill it, up
    // to just below the size of a title, as long as nothing overflows, no image gets smaller and no text is under the arrows.
    const plain = () => document.querySelectorAll(":is(.panels, header, header :is(h1, h2))[style]").forEach(({ style }) => ["font-size", "min-height", "padding-inline-end"].forEach((name) => style.removeProperty(name)));
    // A title gets smaller, within limits, when that keeps it on one line; else it keeps the size of its style over several.
    const lineSize = (heading) => {
        const [least, most] = heading.closest(".layout-title, .layout-section") ? [34, 48] : [26, 34];
        const single = (size) => {
            heading.style.fontSize = `${size}px`;
            return heading.clientHeight < size * 1.8;
        };
        const size = Array.from({ length: most - least + 1 }, (_, less) => most - less).find(single);
        heading.style.removeProperty("font-size");
        return size ?? parseFloat(getComputedStyle(heading).fontSize);
    };
    const texts = (root) => {
        const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
        const found = [];
        while (walk.nextNode()) found.push(walk.currentNode);
        return found;
    };
    const fit = () => {
        const heading = !fixed && Reveal.getCurrentSlide()?.querySelector(":scope > header :is(h1, h2)");
        if (heading && !listTitles.has(Reveal.getCurrentSlide())) heading.style.fontSize = `${lineSize(heading)}px`;
        entitle(Reveal.getCurrentSlide(), true);
        const panels = Reveal.getCurrentSlide()?.querySelector(":scope > .panels");
        if (!panels || fixed || Reveal.isScrollView()) return;
        const { style } = panels;
        ["font-size", "padding-inline-end"].forEach((name) => style.removeProperty(name));
        const corner = document.querySelector(".controls").getBoundingClientRect();
        const lines = document.createRange();
        const under = (node) => {
            lines.selectNodeContents(node);
            return [...lines.getClientRects()].some((line) => line.right > corner.left && line.bottom > corner.top && line.left < corner.right && line.top < corner.bottom);
        };
        const clear = () => !corner.width || !texts(panels).some(under);
        const boxes = regions(panels);
        const images = [...panels.querySelectorAll("img")].map((image) => [image, image.clientHeight]);
        const start = parseFloat(getComputedStyle(panels).fontSize);
        const whole = () => boxes.every(inside) && images.every(([image, height]) => image.clientHeight >= height - 1);
        const fits = (size) => {
            style.fontSize = `${size}px`;
            return whole() && clear();
        };
        // Full slides make room beside the arrows, or get slightly smaller text when their lines then need more height.
        if (!clear()) style.paddingInlineEnd = `${corner.width / Reveal.getScale()}px`;
        const scaled = !panels.closest(".layout-highlight, .layout-statement");
        const grown = Array.from({ length: scaled ? Math.max(0, Math.floor(28 - start)) : 0 }, (_, step) => start + step + 1);
        const over = grown.findIndex((size) => !fits(size));
        const best = over < 0 ? grown.at(-1) : grown[over - 1];
        const smaller = best || (style.removeProperty("font-size"), whole()) ? 0 : [0.5, 1, 1.5, 2, 2.5, 3].map((less) => start - less).find((size) => size >= 15 && fits(size));
        if (best || smaller) style.fontSize = `${best || smaller}px`;
        else style.removeProperty("font-size");
    };
    addEventListener("beforeprint", () => { plain(); enlist(); flow(true); });
    addEventListener("afterprint", () => { flow(); stepSlides.forEach((slide) => entitle(slide)); fit(); });
    // A page shown inside another page has no address of its own to keep the slide number in.
    const started = Reveal.initialize({ ...settings, ...shape(), hash: settings.hash && location.protocol !== "about:", plugins: [...base, ...extra, fill] });
    // The menu button and the dots for the slides below a topic are links without text, and the dots are made again on each topic.
    const label = () => {
        document.querySelector(".slide-menu-button a")?.setAttribute("aria-label", "Slide menu");
        document.querySelectorAll(".verticator a").forEach((dot, index) => dot.setAttribute("aria-label", index ? `Slide ${index} below this topic` : "This topic"));
    };
    // The menu adds its button once its styles have loaded, which can be after the deck is ready.
    document.querySelector(".reveal").addEventListener("menu-ready", () => { label(); relist(); });
    started.then(() => {
        const dots = document.querySelector(".verticator");
        label();
        stepSlides.forEach((slide) => entitle(slide));
        fit();
        Reveal.on("slidechanged", fit);
        ["fragmentshown", "fragmenthidden"].forEach((name) => Reveal.on(name, () => Reveal.getCurrentSlide().querySelector(".sequence") && fit()));
        addEventListener("resize", () => { plain(); fit(); });
        // RevealJS makes every slide anew when it leaves the scrolling view, a moment after the window changes.
        Reveal.on("sync", () => queueMicrotask(() => { if (!flowing.every(({ slides }) => slides[0].isConnected)) { flow(); fit(); } }));
        document.fonts.ready.then(fit);
        if (dots) new MutationObserver(label).observe(dots, { childList: true });
        // The dots appear on a move to another topic, so the topic the deck opens on is reported as one.
        const { h: indexh, v: indexv = 0 } = Reveal.getIndices();
        if (dots) Reveal.dispatchEvent({ type: "slidechanged-h", data: { currentSlide: Reveal.getCurrentSlide(), indexh, indexv, previousSlide: null } });
    });
})
