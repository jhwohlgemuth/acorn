import { expect, userEvent } from "storybook/test";
import { metadata } from "../story.js";

const base = metadata("slide-controls");

async function play(context) {
    await base.play(context);
    const { canvasElement, step } = context;
    for (const group of canvasElement.querySelectorAll("[data-selected]")) {
        const buttons = [...group.querySelectorAll(":scope > button:enabled")];
        if (buttons.length > 1) {
            await step(`${group.getAttribute("aria-label")} slides its highlight to the chosen option`, async () => {
                const original = group.dataset.selected;
                const target = buttons.find((button) => button.dataset.value !== original);
                await userEvent.click(target);
                await expect(group).toHaveAttribute("data-selected", target.dataset.value);
                await expect(target).toHaveAttribute("aria-pressed", "true");
                await userEvent.click(buttons.find((button) => button.dataset.value === original));
                await expect(group).toHaveAttribute("data-selected", original);
            });
        }
    }
    const multiple = canvasElement.querySelector(".skip-check-choices:not([data-selected])");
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

export default { title: "Controls/Slide controls", ...base, play };

export const AllStates = {};
export const ThreeOptions = { args: { specimen: "slide-controls-three" } };
export const TwoState = { args: { specimen: "slide-controls-two-state" } };
export const IconOptions = { args: { specimen: "slide-controls-icon" } };
export const SortKeyAndDirection = { args: { specimen: "slide-controls-sort" } };
export const ShowFilters = { args: { specimen: "slide-controls-filters" } };
export const MultiSelect = { args: { specimen: "slide-controls-multiple" } };
export const GridAccents = { args: { specimen: "slide-controls-accents" }, globals: { appearance: "grid" } };
export const Mobile = {
    globals: { viewport: { value: "mobile", isRotated: false } },
    parameters: { docs: { description: { story: "Touch layouts give every option at least a 44px square target." } } },
};
export const DisabledControls = { args: { disableControls: true } };
