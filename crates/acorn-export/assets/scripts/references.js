// SPDX-License-Identifier: MIT
// Show a reference where a slide names it. Pointing at its number shows a card, and pressing the number keeps the card
// open with a link to the list of references, which then has a way back. Without this script a number is a plain link.
window.RevealReferences = () => ({
    id: "references",
    init: (deck) => {
        const root = document.querySelector(".reveal");
        const card = Object.assign(document.createElement("div"), { className: "reference-card", hidden: true });
        const back = Object.assign(document.createElement("button"), { className: "reference-back", type: "button" });
        let [open, pinned, from] = [null, false, null];
        root.append(card);
        const listed = (anchor) => anchor.dataset.references.split(" ").map((id) => document.getElementById(id)).filter(Boolean);
        const hide = () => {
            open?.removeAttribute("aria-expanded");
            [open, pinned, card.hidden] = [null, false, true];
        };
        const place = (anchor) => {
            const [box, frame] = [anchor.getBoundingClientRect(), root.getBoundingClientRect()];
            const { offsetHeight: height, offsetWidth: width } = card;
            const below = box.bottom + 8 + height <= frame.bottom;
            const left = Math.min(Math.max(box.left - 24, frame.left + 8), frame.right - width - 8);
            card.style.left = `${left - frame.left}px`;
            card.style.top = `${Math.max(8, (below ? box.bottom + 8 : box.top - 8 - height) - frame.top)}px`;
        };
        const show = (anchor, keep) => {
            const all = Object.assign(document.createElement("button"), { className: "reference-all", textContent: "All references", type: "button" });
            const list = document.createElement("ol");
            list.append(...listed(anchor).map((item) => {
                const copy = item.cloneNode(true);
                copy.removeAttribute("id");
                copy.querySelector(".reference-back")?.remove();
                return copy;
            }));
            all.addEventListener("click", () => {
                const [target] = listed(anchor);
                from = deck.getIndices();
                hide();
                deck.slide(...Object.values(deck.getIndices(target.closest(".slides section"))).slice(0, 2));
                back.textContent = "Back";
                target.append(back);
                back.focus({ preventScroll: true });
            });
            if (open !== anchor) hide();
            card.replaceChildren(list, ...(keep ? [all] : []));
            [open, pinned, card.hidden] = [anchor, keep, false];
            if (keep) anchor.setAttribute("aria-expanded", "true");
            place(anchor);
        };
        const cite = (event) => event.target.closest?.(".cite a");
        back.addEventListener("click", () => {
            back.remove();
            deck.slide(from.h, from.v, from.f);
        });
        root.addEventListener("pointerover", (event) => {
            const anchor = cite(event);
            if (event.pointerType !== "mouse" || pinned) return;
            if (anchor) show(anchor, false);
            else if (!event.target.closest(".reference-card")) hide();
        });
        root.addEventListener("focusin", (event) => cite(event) && !pinned && show(cite(event), false));
        root.addEventListener("focusout", (event) => cite(event) && !pinned && hide());
        // RevealJS follows links between slides, so this takes the ones to references first.
        document.addEventListener("click", (event) => {
            const anchor = cite(event);
            if (anchor) {
                event.preventDefault();
                event.stopPropagation();
                if (pinned && open === anchor) hide();
                else show(anchor, true);
            } else if (!card.contains(event.target)) hide();
        }, true);
        // Escape closes the card before RevealJS takes it for the overview.
        document.addEventListener("keydown", (event) => {
            if (event.key !== "Escape" || card.hidden) return;
            hide();
            event.stopPropagation();
        }, true);
        deck.on("slidechanged", ({ currentSlide }) => {
            hide();
            if (!currentSlide.contains(back)) back.remove();
        });
    },
});
