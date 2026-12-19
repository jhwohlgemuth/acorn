//! Plan detail: the read-only drawer view of one plan or Epic.
//!
//! Markdown becomes a typed [`Node`](markdown::Node) tree, so raw HTML is only ever shown as text. Every link
//! resolves to an [`Href`](markdown::Href) before it is drawn: plans and adjacent documents open inside the drawer,
//! headings scroll within it, `http`, `https` and `mailto` links open in a new tab, and anything else is shown as
//! inert text. Wiki assets display from the loaded workspace; Pikchr assets and `pikchr` code fences are drawn by
//! the vendored Pikchr WebAssembly renderer, with their source kept beside the diagram.
//!
//! - [`markdown`](self::markdown): Markdown parsing into [`Node`](markdown::Node)s and link resolution.
//! - [`phase`]: phase links, parsed facts and phase sections.
//! - [`panel`]: the drawer components.
//! - [`render`]: drawing nodes, links and assets.
//! - [`slideshow`]: plan assets as slides of the shared full-screen slideshow.
pub(crate) mod markdown;
mod panel;
pub(crate) mod phase;
pub(crate) mod render;
mod slideshow;

use acorn_schema::planning::{Kind, Plan};
use acorn_web::session::{SuppliedFile, Workspace};
pub(crate) use panel::{OpenPlanDetail, PlanDetail};

/// Agent prompts for this plan, labeled, naming its source so an agent opens the same file.
pub(crate) fn commands(plan: &Plan, origin: &str) -> Vec<(&'static str, String)> {
    let location = format!("{}/{}", plan.root, plan.path);
    let place = if origin.is_empty() {
        location.clone()
    } else {
        format!("{location} in {origin}")
    };
    let next = plan.next_phase().map(|phase| {
        (
            "Execute next phase",
            format!("Use the planning skill to execute {} of {place}.", phase.id),
        )
    });
    let coordinate = (plan.kind == Kind::Epic).then(|| {
        (
            "Review Epic",
            format!("Use the planning skill to review the Epic {place} and its child plans; prune completed work."),
        )
    });
    let review = (
        "Review plan",
        format!("Use the planning skill to review {place} against the current code; prune completed work."),
    );
    next.into_iter()
        .chain(coordinate)
        .chain((plan.kind != Kind::Epic).then_some(review))
        .collect()
}
/// Workspace file holding a wiki-relative path of this plan's wiki.
pub(crate) fn file<'w>(workspace: &'w Workspace, plan: &Plan, relative: &str) -> Option<&'w SuppliedFile> {
    let target = format!("{}/{relative}", plan.root);
    let bucket = plan.bucket.as_ref().map(|bucket| bucket.name.as_str());
    workspace.files.iter().find(|candidate| {
        let (owner, path) = workspace.planning_location(&candidate.path);
        path == target && owner.as_ref().map(|owner| owner.name.as_str()) == bucket
    })
}
/// Display name of a plan kind.
pub(crate) fn kind_name(kind: Kind) -> &'static str {
    match kind {
        | Kind::Epic => "Epic",
        | Kind::Plan => "Plan",
    }
}
