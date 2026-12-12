//! Bounded `.wiki` planning portfolio projection over caller-supplied workspace files.
//!
//! The binding parses only the files a caller supplies, so the same request always yields the same portfolio. It
//! carries bucket provenance through [`WorkspaceFile::bucket`] and never reads a filesystem, network, or storage.
use acorn_schema::planning::{Portfolio, PortfolioSummary, WorkspaceFile};
use acorn_schema::util::constants::app::{MAX_PLANNING_FILES, MAX_PLANNING_TOTAL_BYTES};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const PLANNING_TYPESCRIPT_DEFINITIONS: &str = r#"
export interface PlanningWorkspaceFile {
  bucket?: { name: string; source?: { kind: string; locator: string } };
  path: string;
  size: number;
  text?: string;
}
export interface PlanningRequest {
  files: PlanningWorkspaceFile[];
}
export interface PlanningResult {
  portfolio: Record<string, unknown>;
  summary: Record<string, unknown>;
}
"#;
#[wasm_bindgen]
extern "C" {
    /// JavaScript planning request accepted by [`plan_portfolio`].
    #[wasm_bindgen(typescript_type = "PlanningRequest")]
    pub type JsPlanningRequest;
    /// JavaScript planning result returned by [`plan_portfolio`].
    #[wasm_bindgen(typescript_type = "PlanningResult")]
    pub type JsPlanningResult;
}
/// Workspace files offered to the planning parser.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PlanningRequest {
    /// Bucket-relative files; Markdown carries text, assets and research files carry only path and size.
    pub files: Vec<WorkspaceFile>,
}
/// Parsed portfolio and its dashboard totals.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PlanningResult {
    /// Plans, edges, ranking, sources, and diagnostics.
    pub portfolio: Portfolio,
    /// Dashboard totals derived from [`PlanningResult::portfolio`].
    pub summary: PortfolioSummary,
}
/// Parse a bounded planning request into a deterministic portfolio and summary.
///
/// Rejects requests with more than [`MAX_PLANNING_FILES`] files or declared sizes over [`MAX_PLANNING_TOTAL_BYTES`];
/// within those bounds, malformed plans become located diagnostics rather than errors.
pub fn plan(request: &PlanningRequest) -> Result<PlanningResult, String> {
    let count = request.files.len();
    let bytes = request.files.iter().fold(0_u64, |total, file| total.saturating_add(file.size));
    let within = count <= MAX_PLANNING_FILES && bytes <= MAX_PLANNING_TOTAL_BYTES;
    match within {
        | true => {
            let portfolio = Portfolio::new(&request.files);
            let summary = PortfolioSummary::new(&portfolio);
            Ok(PlanningResult { portfolio, summary })
        }
        | false => Err(format!(
            "Planning request has {count} files and {bytes} bytes; the limit is {MAX_PLANNING_FILES} files and {MAX_PLANNING_TOTAL_BYTES} bytes"
        )),
    }
}
/// Parse every `.wiki` root in caller-supplied workspace files.
///
/// Returns plans, Plan Network edges, authoritative ranking, source modes, diagnostics, and dashboard totals.
#[wasm_bindgen(js_name = planPortfolio)]
pub fn plan_portfolio(request: JsPlanningRequest) -> Result<JsPlanningResult, JsValue> {
    serde_wasm_bindgen::from_value::<PlanningRequest>(request.into())
        .map_err(|why| why.to_string())
        .and_then(|request| plan(&request))
        .map_err(|why| JsValue::from_str(&why))
        .and_then(|result| super::serialize_json_compatible(&result))
        .map(JsValue::unchecked_into)
}

#[cfg(test)]
mod tests;
