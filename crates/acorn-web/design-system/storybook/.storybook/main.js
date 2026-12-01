import { themePackages } from "../../../scripts/theme-vite-plugin.mjs";

export default {
    addons: ["@storybook/addon-docs", "@storybook/addon-a11y"],
    core: { disableTelemetry: true },
    framework: "@storybook/html-vite",
    staticDirs: [{ from: "../../oakley", to: "/oakley" }],
    viteFinal: (config) => ({ ...config, plugins: [...(config.plugins ?? []), themePackages()] }),
    stories: ["../stories/*.stories.js"],
};
