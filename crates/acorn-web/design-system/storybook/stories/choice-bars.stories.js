import { expect, userEvent, waitFor } from "storybook/test";
import { metadata } from "../story.js";

const base = metadata("choice-bars");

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
    const stepper = canvasElement.querySelector(".integer-stepper");
    if (stepper && !stepper.querySelector("input").disabled) {
        await step("Stepper buttons change the value within its bounds", async () => {
            const input = stepper.querySelector("input");
            const [decrease, increase] = stepper.querySelectorAll("button");
            const original = input.value;
            await userEvent.click(increase);
            await expect(input).toHaveValue(Number(original) + 1);
            await userEvent.click(decrease);
            await expect(input).toHaveValue(Number(original));
        });
    }
}

export default {
    title: "Controls/Choice bars",
    ...base,
    parameters: {
        ...base.parameters,
        docs: { description: { component: `${base.parameters.docs.description.component} Choice bars run the production layout scripts: below 700px, or whenever the options are wider than their container, they switch to chevron mode with three options per page.` } },
    },
    play,
};

export const AllStates = {};
export const Default = { args: { specimen: "choice-bars-default" } };
export const Toggle = { args: { specimen: "choice-bars-toggle" } };
export const Disabled = { args: { specimen: "choice-bars-disabled" } };
export const ChevronOverflow = { args: { specimen: "choice-bars-chevron" } };
export const NumberStepper = { args: { specimen: "choice-bars-stepper" } };
export const MobileChevron = {
    args: { specimen: "choice-bars-default" },
    globals: { viewport: { value: "mobile", isRotated: false } },
    parameters: { docs: { description: { story: "At the 390px viewport every choice bar uses touch-sized options and pages three at a time with chevron arrows." } } },
};
export const DisabledControls = { args: { disableControls: true } };
