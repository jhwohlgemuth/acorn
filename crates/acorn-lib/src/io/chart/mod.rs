//! Chart generation for export artifacts
use crate::io::ApiResult;
#[cfg(feature = "chart")]
use crate::io::InputOutput;
#[cfg(feature = "chart")]
use crate::util::StringConversion;
use acorn_core::prelude::HashMap;
use acorn_core::prelude::Vec;
use acorn_schema::standard::rads::aspect::{AspectAttribute, AspectFramework, AspectLevel};
#[cfg(feature = "chart")]
use acorn_schema::standard::rads::ResearchActivity;
use bon::Builder;
use color_eyre::eyre::eyre;
use resvg::{tiny_skia, usvg};
#[cfg(feature = "chart")]
use std::path::PathBuf;
use strum::IntoEnumIterator;

/// View box with room for the labels, which stand outside the disc.
const LABELED_VIEW_BOX: &str = "-150 -150 300 300";
const LABEL_DISTANCE: i64 = 98;
const PNG_SCALE: u32 = 2;
const SCORE_DISTANCE: i64 = 53;
const SIZE: u32 = 300;
/// File type rendered for an ASPECT chart.
#[derive(Clone, Copy, Default)]
pub enum ChartFileType {
    /// Portable Network Graphics.
    Png,
    /// Scalable Vector Graphics.
    #[default]
    Svg,
}
/// Controls ASPECT chart rendering.
#[derive(Builder, Clone, Copy, Default)]
#[builder(start_fn = init)]
pub struct ChartOptions {
    /// Rendered chart file type.
    #[builder(default, into)]
    pub file_type: ChartFileType,
    /// Show ASPECT attribute labels.
    #[builder(default)]
    pub show_labels: bool,
    /// Show ASPECT numeric scores.
    #[builder(default)]
    pub show_scores: bool,
}
impl From<&str> for ChartFileType {
    fn from(value: &str) -> Self {
        match value.to_ascii_lowercase().as_str() {
            | "png" => Self::Png,
            | _ => Self::Svg,
        }
    }
}
impl ChartOptions {
    /// Render an ASPECT rose chart when at least one scalar attribute is present.
    pub fn render(self, aspect: Option<&AspectFramework>) -> ApiResult<Option<Vec<u8>>> {
        match (self.file_type, self.render_svg(aspect)) {
            | (_, None) => Ok(None),
            | (ChartFileType::Svg, Some(svg)) => Ok(Some(svg.into_bytes())),
            | (ChartFileType::Png, Some(svg)) => {
                let mut options = usvg::Options::default();
                options.fontdb_mut().load_system_fonts();
                usvg::Tree::from_str(&svg, &options)
                    .map_err(|why| eyre!("Failed to parse ASPECT rose chart SVG — {why}"))
                    .and_then(|tree| {
                        tiny_skia::Pixmap::new(SIZE * PNG_SCALE, SIZE * PNG_SCALE)
                            .ok_or_else(|| eyre!("Failed to allocate ASPECT rose chart image"))
                            .and_then(|mut pixmap| {
                                let scale = PNG_SCALE as f32;
                                resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
                                pixmap
                                    .encode_png()
                                    .map(Some)
                                    .map_err(|why| eyre!("Failed to encode ASPECT rose chart PNG — {why}"))
                            })
                    })
            }
        }
    }
    /// Render ASPECT rose charts for research activity files.
    #[cfg(feature = "chart")]
    pub fn render_aspect_charts(self, paths: &[PathBuf]) -> ApiResult<HashMap<PathBuf, Option<Vec<u8>>>> {
        paths
            .iter()
            .map(|path| match ResearchActivity::read(path.clone()) {
                | Ok(data) => self.render(data.aspect.as_ref()).map(|chart| (path.clone(), chart)),
                | Err(why) => Err(eyre!("Read data for ASPECT chart at {} — {why}", path.to_absolute_path())),
            })
            .collect()
    }
    /// What an attribute adds to the chart: its quarter, and the texts that are asked for.
    fn render_attribute(self, attribute: AspectAttribute, level: Option<&AspectLevel>) -> String {
        let path = level.and_then(|level| attribute.quarter(u64::from(level.score).saturating_mul(10)));
        let quarter = path.map(|path| format!(r#"<path d="{path}" fill="{}"/>"#, attribute.color()));
        let label = self.show_labels.then(|| text("label", attribute, LABEL_DISTANCE, &attribute.to_string()));
        let score = self.show_scores.then(|| {
            let score = level.map_or_else(|| "N/A".to_string(), |level| format!("{}/{}", level.score, AspectAttribute::HIGHEST));
            text("score", attribute, SCORE_DISTANCE, &score)
        });
        [quarter, label, score].into_iter().flatten().collect()
    }
    fn render_svg(self, aspect: Option<&AspectFramework>) -> Option<String> {
        let levels = aspect.map(AspectFramework::levels).unwrap_or_default();
        (!levels.is_empty()).then(|| {
            let view_box = if self.show_labels { LABELED_VIEW_BOX } else { AspectAttribute::VIEW_BOX };
            let sectors = AspectAttribute::iter()
                .map(|attribute| self.render_attribute(attribute, levels.iter().find(|level| level.attribute == attribute)))
                .collect::<String>();
            let (disc, radius) = (AspectAttribute::DISC_COLOR, AspectAttribute::DISC_RADIUS);
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}" viewBox="{view_box}" role="img" aria-labelledby="title description">
<title id="title">ASPECT rose chart</title><desc id="description">Levels of autonomy, motivity, portability, and maturity.</desc>
<style>text{{font-family:Arial,"DejaVu Sans",sans-serif;text-anchor:middle;dominant-baseline:middle;fill:#20242a}}.label{{font-size:12px;font-weight:600}}.score{{font-size:11px;paint-order:stroke;stroke:#fff;stroke-width:3px;stroke-linejoin:round}}</style>
<rect x="-150" y="-150" width="{SIZE}" height="{SIZE}" fill="#fff"/><circle r="{radius}" fill="{disc}"/>
{sectors}</svg>"##
            )
        })
    }
}
/// Text in the middle of an attribute's quarter, at a distance from both axes.
fn text(class: &str, attribute: AspectAttribute, distance: i64, text: &str) -> String {
    let (right, below) = attribute.direction();
    let (x, y) = (right.saturating_mul(distance), below.saturating_mul(distance));
    format!(r#"<text x="{x}" y="{y}" class="{class}">{text}</text>"#)
}
#[cfg(test)]
mod tests;
