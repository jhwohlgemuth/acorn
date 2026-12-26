// What a slide is checked for, shared by the deck checks and the design loop.
/** Go on to the next slide as a presenter does, through every step of the current one; `each` runs at each step. */
export async function nextSlide(page, key = "Space", each = async () => {}) {
    const left = () => page.evaluate(() => window.Reveal.getCurrentSlide().querySelectorAll(".fragment:not(.visible)").length);
    for (let steps = await left(); steps > 0; steps -= 1) {
        await page.keyboard.press(key);
        await page.waitForFunction((count) => window.Reveal.getCurrentSlide().querySelectorAll(".fragment:not(.visible)").length < count, steps);
        await each();
    }
    await page.keyboard.press(key);
}
// Runs in the page: text that leaves its slide, overlapping regions, broken images, and contrast below WCAG 2.2 AA.
export function inspectSlide() {
    const slide = window.Reveal.getCurrentSlide();
    const scale = window.Reveal.getScale();
    const frame = slide.getBoundingClientRect();
    const problems = [];
    const describe = (node) => `<${node.localName}> ${node.textContent.trim().slice(0, 60)}`;
    const channel = (value) => (value / 255 <= 0.04045 ? value / 255 / 12.92 : ((value / 255 + 0.055) / 1.055) ** 2.4);
    const luminance = ([red, green, blue]) => 0.2126 * channel(red) + 0.7152 * channel(green) + 0.0722 * channel(blue);
    const colour = (text) => (text.match(/[\d.]+/g) ?? []).map(Number);
    const backdrop = (node) => {
        for (let at = node; at; at = at.parentElement) {
            const found = colour(getComputedStyle(at).backgroundColor);
            if (found.length >= 3 && found[3] !== 0) return found;
        }
        return [255, 255, 255];
    };
    // A chart keeps its table for screen readers, clipped to nothing.
    const clipped = (node) => getComputedStyle(node.closest("table") ?? node).clipPath === "inset(50%)";
    const footer = slide.querySelector("footer")?.getBoundingClientRect();
    const labels = slide.querySelector(".labels")?.getBoundingClientRect();
    const body = slide.querySelector(".panels")?.getBoundingClientRect();
    const band = (slide.querySelector(".brand") ?? slide.querySelector("footer"))?.getBoundingClientRect();
    if (slide.querySelector(".panel") && body.bottom > (band?.top ?? frame.bottom) - 23 * scale) problems.push("the body is close to the bottom of the slide");
    // An image that opens a column starts level with the first section beside it, at the top of the body.
    for (const image of slide.querySelectorAll(".column > .panel-media:first-child figure > img:first-child")) {
        if (Math.abs(image.getBoundingClientRect().top - body.top) > 2) problems.push(`image below the top of the body: ${image.alt}`);
    }
    const floor = Math.min(footer?.top ?? Infinity, labels && labels.top > frame.top + 300 * scale ? labels.top : Infinity, frame.bottom);
    for (const node of slide.querySelectorAll("h1,h2,h3,h4,p,li,dt,dd,th,td,code,figcaption,img,footer span,.tablechart-name,.tablechart-value")) {
        if (node.closest(".notes") || node.matches(".tablechart-probe") || clipped(node)) continue;
        const box = node.getBoundingClientRect();
        const limit = node.closest("footer,.labels") ? frame.bottom : floor;
        if (box.bottom > limit + 1 || box.right > frame.right + 1 || box.left < frame.left - 1 || box.top < frame.top - 1) problems.push(`outside: ${describe(node)}`);
        if (node.localName === "img") {
            if (!node.complete || !node.naturalWidth || box.height < 40 * scale) problems.push(`image: ${node.alt}`);
            if (!node.alt) problems.push("image without alternative text");
            continue;
        }
        const style = getComputedStyle(node);
        if (parseFloat(style.fontSize) < 15) problems.push(`small text: ${describe(node)}`);
        const [light, dark] = [luminance(colour(style.color)), luminance(backdrop(node))].sort((a, b) => b - a);
        if (node.textContent.trim() && (light + 0.05) / (dark + 0.05) < 4.5) problems.push(`contrast: ${describe(node)}`);
    }
    const words = document.createRange();
    for (const node of labels ? slide.querySelectorAll("h1,h2,.subtitle") : []) {
        words.selectNodeContents(node);
        const covered = [...words.getClientRects()].some((line) => line.right > labels.left && line.left < labels.right && line.bottom > labels.top && line.top < labels.bottom);
        if (covered) problems.push(`label covered: ${describe(node)}`);
    }
    const marks = [...slide.querySelectorAll(".brand span")];
    if (getComputedStyle(document.documentElement).getPropertyValue("--deck-logo-ornl") && marks.length !== 2) problems.push("a branded slide needs both logos");
    const logos = marks.map((mark) => mark.getBoundingClientRect());
    if (logos.some((mark) => mark.height < 28 * scale || mark.top < frame.top || mark.bottom > frame.bottom + 1)) problems.push("a logo is not fully shown");
    // Every line of text must be the topmost thing at its start, middle and end, and clear of the logos.
    for (const node of slide.querySelectorAll("h1,h2,h3,h4,p,li,dt,dd,th,td,pre,figcaption,footer span")) {
        if (node.closest(".notes") || clipped(node)) continue;
        words.selectNodeContents(node);
        const lines = [...words.getClientRects()].filter((line) => line.width > 4 && line.height > 4);
        const inset = 2 * Math.max(1, scale);
        const hidden = lines.some((line) => [line.left + inset, (line.left + line.right) / 2, line.right - inset].some((x) => {
            const top = document.elementFromPoint(x, (line.top + line.bottom) / 2);
            return !top || !(node.contains(top) || top.contains(node));
        }));
        const under = lines.some((line) => logos.some((mark) => line.right > mark.left && line.left < mark.right && line.bottom > mark.top && line.top < mark.bottom));
        if (hidden || under) problems.push(`covered text: ${describe(node)}`);
    }
    const number = document.querySelector(".slide-number");
    const [bright, dim] = [luminance(colour(getComputedStyle(number).color)), luminance(backdrop(number))].sort((a, b) => b - a);
    if ((bright + 0.05) / (dim + 0.05) < 4.5) problems.push("slide number contrast");
    const panels = [...slide.querySelectorAll(".panel")].map((panel) => [panel, panel.getBoundingClientRect()]);
    panels.forEach(([panel, box], index) => panels.slice(index + 1).forEach(([other, next]) => {
        const across = Math.min(box.right, next.right) - Math.max(box.left, next.left);
        const down = Math.min(box.bottom, next.bottom) - Math.max(box.top, next.top);
        // Firefox counts a tall fallback font past its line box, by a few pixels; a real spill is at least one line.
        const spills = panel.scrollHeight > panel.clientHeight + 6;
        if ((across > 1 && down > 1) || spills) problems.push(`overlap: ${describe(panel)} / ${describe(other)}`);
    }));
    if (slide.querySelectorAll("h1,h2").length !== 1) problems.push("a slide needs one main heading");
    return problems;
}
// Runs in the page: how far the content of a slide reaches, as a share of the screen, and the title of the slide.
export function measureSlide() {
    const slide = window.Reveal.getCurrentSlide();
    const words = document.createRange();
    const boxes = [...slide.querySelectorAll("h1,h2,h3,h4,p,li,dt,dd,th,td,pre,figcaption,img")].filter((node) => !node.closest(".notes,.labels,footer")).flatMap((node) => {
        if (node.localName === "img") return [node.getBoundingClientRect()];
        words.selectNodeContents(node);
        return [...words.getClientRects()];
    }).filter((box) => box.width && box.height);
    const reach = (low, high, size) => Math.round((Math.max(...boxes.map((box) => box[high])) - Math.min(...boxes.map((box) => box[low]))) / size * 100);
    const { h, v = 0 } = window.Reveal.getIndices();
    return { h, title: slide.querySelector("h1,h2")?.textContent ?? "", used: boxes.length ? [reach("left", "right", innerWidth), reach("top", "bottom", innerHeight)] : [0, 0], v };
}
