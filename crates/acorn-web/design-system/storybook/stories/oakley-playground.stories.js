import { themeIds } from "../../../assets/generated/themes/registry.mjs";
import { expect, userEvent, waitFor, within } from "storybook/test";

export default {
    title: "Agent/Oakley playground",
    args: { ink: "accent", state: "idle", statusColors: false, style: "smooth", theme: "dark" },
    argTypes: {
        ink: { control: "inline-radio", options: ["accent", "neutral"] },
        state: { control: "select", options: ["idle", "thinking", "speaking", "news"] },
        statusColors: { control: "boolean" },
        style: { control: "inline-radio", options: ["smooth", "pixel"] },
        theme: { control: "select", options: ["system", ...themeIds] },
    },
    parameters: {
        a11y: { context: "iframe" },
        docs: { description: { component: "The complete original Oakley preview, embedded directly without copying its implementation. Use its own controls for System/Dark/Light/Grid/USWDS/Retro, Smooth/Pixel, ink, antenna colors, four states, nine actions, anatomy, sizes, and the working validation/chat launcher. Its theme/style preferences persist as in the standalone preview. Storybook's Appearance and Motion controls apply to catalog stories; this preview retains its own theme controls and respects the browser's reduced-motion preference. Accessibility inspection of the embedded document still needs the standalone preview's checks." } },
    },
};

export const InteractivePreview = {
    render: (args) => {
        const wrapper = document.createElement("section");
        wrapper.className = "story-preview oakley-playground";
        wrapper.dataset.checks = "pending";
        const frame = document.createElement("iframe");
        frame.title = "Oakley interactive preview";
        frame.src = "./oakley/index.html";
        frame.addEventListener("load", () => {
            const doc = frame.contentDocument;
            const catalogLink = doc.querySelector("[data-catalog-link]");
            if (catalogLink) {
                catalogLink.href = new URL("./?path=/story/agent-agent-avatar-oakley--all-states", window.location.href).href;
                catalogLink.target = "_top";
            }
            doc.querySelector(`[data-choice="${args.theme}"]`).click();
            doc.querySelector(`[data-style="${args.style}"]`).click();
            doc.querySelector(`[data-state="${args.state}"]`).click();
            const ink = doc.querySelector("#ink");
            ink.value = args.ink;
            ink.dispatchEvent(new frame.contentWindow.Event("change", { bubbles: true }));
            const status = doc.querySelector("#status");
            status.checked = args.statusColors;
            status.dispatchEvent(new frame.contentWindow.Event("change", { bubbles: true }));
            frame.dataset.configured = "true";
        });
        wrapper.append(frame);
        return wrapper;
    },
    play: async ({ args, canvasElement, step }) => {
        const frame = canvasElement.querySelector("iframe");
        await waitFor(() => expect(frame.dataset.configured).toBe("true"));
        await waitFor(() => expect(frame.contentDocument?.querySelector("#heroAv svg")).toBeTruthy());
        const body = frame.contentDocument.body;
        await step("Apply the selected theme, drawing style and state", async () => {
            await expect(body.querySelector("#themeBtns [aria-pressed=true]")).toHaveAttribute("data-choice", args.theme);
            await expect(body.querySelector("#styleBtns [aria-pressed=true]")).toHaveAttribute("data-style", args.style);
            await expect(body.querySelector("#roState")).toHaveTextContent(args.state);
            await expect(body.querySelector("#ink")).toHaveValue(args.ink);
            await expect(body.querySelector("#status").checked).toBe(args.statusColors);
        });
        await step("Load the complete state, action and size inventories", async () => {
            await expect(body.querySelectorAll("#states .card").length).toBe(4);
            await expect(body.querySelectorAll("#actions .card").length).toBe(9);
            await expect(body.querySelectorAll("#sizesGrid figure").length).toBe(6);
        });
        await step("Drive the original state and action controls", async () => {
            await userEvent.click(within(body.querySelector("#stateBtns")).getByRole("button", { name: "Thinking", exact: true }));
            await expect(body.querySelector("#roState")).toHaveTextContent("thinking");
            await userEvent.click(within(body.querySelector("#actionBtns")).getByRole("button", { name: "Wink", exact: true }));
            await expect(body.querySelector("#roAction")).toHaveTextContent("wink");
            await userEvent.click(body.querySelector(`[data-state="${args.state}"]`));
        });
        canvasElement.querySelector(".story-preview").dataset.checks = "passed";
    },
};

export const HasNews = { ...InteractivePreview, args: { state: "news" } };
export const Light = { ...InteractivePreview, args: { theme: "light" } };
export const NeutralInk = { ...InteractivePreview, args: { ink: "neutral", theme: "light" } };
export const Pixel = { ...InteractivePreview, args: { style: "pixel" } };
export const RetroPixel = { ...InteractivePreview, args: { style: "pixel", theme: "retro" } };
export const Speaking = { ...InteractivePreview, args: { state: "speaking" } };
export const StatusAntenna = { ...InteractivePreview, args: { state: "thinking", statusColors: true } };
export const Thinking = { ...InteractivePreview, args: { state: "thinking" } };
export const USWDS = { ...InteractivePreview, args: { theme: "uswds" } };
