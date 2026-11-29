export default {
    addons: ["@storybook/addon-docs", "@storybook/addon-a11y"],
    core: { disableTelemetry: true },
    framework: "@storybook/html-vite",
    staticDirs: [{ from: "../../oakley", to: "/oakley" }],
    stories: ["../stories/*.stories.js"],
};
