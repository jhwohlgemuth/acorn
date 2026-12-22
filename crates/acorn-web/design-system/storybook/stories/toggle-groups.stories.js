import { expect, userEvent, waitFor } from "storybook/test";
import { metadata } from "../story.js";

const base = metadata("toggle-groups");
const index = (group) => group.style.getPropertyValue("--choice-index") || "0";

async function play(context) {
    await base.play(context);
    const { canvasElement, step } = context;
    const chevron = [...canvasElement.querySelectorAll(".choice-control")].find((control) => control.querySelectorAll(".choice-bar button").length > 6);
    if (chevron) {
        await step("Overflowing options switch to chevron mode and page three at a time", async () => {
            const scroll = chevron.querySelector(".choice-scroll");
            const [previous, next] = chevron.querySelectorAll(".choice-arrow");
            await waitFor(() => expect(chevron).toHaveAttribute("data-overflow", "true"));
            await waitFor(() => expect(next).toBeVisible());
            scroll.scrollLeft = 0;
            await waitFor(() => expect(previous).toBeDisabled());
            await userEvent.click(next);
            await waitFor(() => expect(scroll.scrollLeft).toBeGreaterThan(0));
            await waitFor(() => expect(previous).toBeEnabled());
            const option = chevron.querySelectorAll(".choice-bar button")[4];
            await userEvent.click(option);
            await expect(option).toHaveAttribute("aria-pressed", "true");
        });
    }
    for (const group of canvasElement.querySelectorAll(".vocabulary-choices, .graph-sort-choices")) {
        const buttons = [...group.querySelectorAll(":scope > button:enabled")];
        if (buttons.length > 1) {
            await step(`${group.getAttribute("aria-label")} slides its highlight to the chosen option`, async () => {
                const original = Number(index(group));
                const target = buttons.find((_, position) => position !== original);
                await userEvent.click(target);
                await expect(index(group)).toBe(String(buttons.indexOf(target)));
                await expect(target).toHaveAttribute("aria-pressed", "true");
                await userEvent.click(buttons[original]);
                await expect(index(group)).toBe(String(original));
            });
        }
    }
    const multiple = canvasElement.querySelector(".skip-check-choices:not(.graph-sort-choices)");
    if (multiple && multiple.querySelector("button:enabled")) {
        await step("Multi-select options toggle independently and All toggles every option", async () => {
            const [all, , links] = multiple.querySelectorAll("button");
            const before = links.getAttribute("aria-pressed");
            await userEvent.click(links);
            await expect(links).not.toHaveAttribute("aria-pressed", before);
            await userEvent.click(links);
            await userEvent.click(all);
            for (const button of multiple.querySelectorAll("button")) await expect(button).toHaveAttribute("aria-pressed", "true");
            await userEvent.click(all);
            for (const button of multiple.querySelectorAll("button")) await expect(button).toHaveAttribute("aria-pressed", "false");
        });
    }
}

export default {
    title: "Controls/Toggle groups",
    ...base,
    parameters: {
        ...base.parameters,
        docs: { description: { component: `${base.parameters.docs.description.component} Choice bars run the production layout scripts: below 700px, or whenever the options are wider than their container, they switch to chevron mode with three options per page. Equal-width groups place their highlight from --choice-index and --choice-count.` } },
    },
    play,
};

export const AllStates = {};
export const Segmented = { args: { specimen: "toggle-groups-segmented" } };
export const Toggle = { args: { specimen: "toggle-groups-toggle" } };
export const Disabled = { args: { specimen: "toggle-groups-disabled" } };
export const ChevronOverflow = { args: { specimen: "toggle-groups-chevron" } };
export const ThreeEqualOptions = { args: { specimen: "toggle-groups-three" } };
export const EqualOffOn = { args: { specimen: "toggle-groups-two-state" } };
export const EqualDisabled = { args: { specimen: "toggle-groups-equal-disabled" } };
export const IconOptions = { args: { specimen: "toggle-groups-icon" } };
export const SortKeyAndDirection = { args: { specimen: "toggle-groups-sort" } };
export const FilterChips = { args: { specimen: "toggle-groups-filters" } };
export const CountedChips = { args: { specimen: "toggle-groups-counted-chips" } };
export const MultiSelect = { args: { specimen: "toggle-groups-multiple" } };
export const Swatches = { args: { specimen: "toggle-groups-accents" }, globals: { appearance: "grid" } };
export const MobileChevron = {
    args: { specimen: "toggle-groups-segmented" },
    globals: { viewport: { value: "mobile", isRotated: false } },
    parameters: { docs: { description: { story: "At the 390px viewport every choice bar uses touch-sized options and pages three at a time with chevron arrows." } } },
};
export const Mobile = {
    globals: { viewport: { value: "mobile", isRotated: false } },
    parameters: { docs: { description: { story: "Touch layouts give every option at least a 44px target." } } },
};
export const DisabledControls = { args: { disableControls: true } };
