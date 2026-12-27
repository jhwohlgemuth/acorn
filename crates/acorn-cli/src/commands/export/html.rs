//! CLI embedded assets for shared logbook report HTML composition.
use crate::template::{generate_font_faces, DataUri, Style};
use acorn::io::{
    export::updates::html::{self as updates_html, LogbookUpdatesHtml as SharedLogbookUpdatesHtml, ReportHtmlAssets},
    ApiResult,
};
use acorn_schema::standard::rads::LogbookUpdates;
use acorn_sdk::assets::{Color, LEAF, ORNL_LOGO};

/// Green of the logo in report footers.
const FOOTER_GREEN: Color = Color::new(0x00, 0x78, 0x33);
pub(crate) trait LogbookUpdatesHtml {
    fn to_html(&self, full_timestamp: bool) -> ApiResult<String>;
    fn to_title_html(&self, full_timestamp: bool) -> ApiResult<String>;
}
impl LogbookUpdatesHtml for LogbookUpdates {
    fn to_html(&self, full_timestamp: bool) -> ApiResult<String> {
        assets().map(|assets| SharedLogbookUpdatesHtml::to_html(self, full_timestamp, &assets))
    }
    fn to_title_html(&self, full_timestamp: bool) -> ApiResult<String> {
        assets().map(|assets| SharedLogbookUpdatesHtml::to_title_html(self, full_timestamp, &assets))
    }
}
pub(crate) fn assets() -> ApiResult<ReportHtmlAssets> {
    DataUri::from_asset("report/title-banner.png")
        .and_then(|title_banner| generate_font_faces().map(|font_faces| (title_banner, font_faces)))
        .and_then(|(title_banner, font_faces)| {
            Style::to_string("updates.css".to_string()).map(|style| {
                ReportHtmlAssets::init()
                    .color_logo(DataUri::from_drawing(ORNL_LOGO, FOOTER_GREEN))
                    .white_logo(DataUri::from_drawing(ORNL_LOGO, Color::WHITE))
                    .leaf_logo(DataUri::from_drawing(LEAF, Color::WHITE))
                    .title_banner(title_banner)
                    .font_faces(font_faces)
                    .style(style)
                    .build()
            })
        })
}
pub(crate) fn combined_html(title: &LogbookUpdates, projects: &[LogbookUpdates], full_timestamp: bool) -> ApiResult<String> {
    assets().map(|assets| updates_html::combine(title, projects, full_timestamp, &assets))
}
pub(crate) fn legend_html() -> ApiResult<String> {
    assets().map(|assets| updates_html::legend_html(&assets))
}
