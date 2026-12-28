import { metadata } from "../story.js";

export default { title: "Workspace/Portfolio tiles and list", ...metadata("portfolio") };

export const AllStates = {};
export const Tile = { args: { specimen: "portfolio-tile" } };
export const List = { args: { specimen: "portfolio-list" } };
export const PlanListRow = { args: { specimen: "portfolio-plan-list" } };
export const FadedPlanRow = { args: { specimen: "portfolio-plan-faded" } };
export const DashboardTiles = { args: { specimen: "portfolio-dashboard-tiles" } };
export const DashboardPopup = { args: { specimen: "portfolio-dashboard-popup" } };
export const DashboardSettings = { args: { specimen: "portfolio-dashboard-settings" } };
export const DashboardControlBar = { args: { specimen: "portfolio-dashboard-toolbar" } };
export const DashboardEditing = { args: { specimen: "portfolio-dashboard-editing" } };
export const DashboardSizeGrid = { args: { specimen: "portfolio-dashboard-size-grid" } };
export const DashboardTilePicker = { args: { specimen: "portfolio-dashboard-catalog" } };
export const Empty = { args: { specimen: "portfolio-empty" } };
export const DisabledControls = { args: { disableControls: true } };
export const LongContent = { args: { specimen: "portfolio-list", text: "A long research activity name to inspect wrapping at narrow viewport sizes" } };
