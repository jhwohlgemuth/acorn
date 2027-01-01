//! Moving around the workspace: pages, their tabs, files, plans and presentations.
use super::{Capability, CapabilityName, Listing, Outcome, Workbench};
use crate::details::Detail;
use crate::planning::PlanningQuery;
use crate::presentations;
use crate::script;
use crate::ui::Route;
use acorn_web::deck::DeckSelection;
use dioxus::prelude::*;
use schemars::JsonSchema;
use serde::Deserialize;
use strum::Display;

pub(super) const CAPABILITIES: &[Listing] = &[
    Listing::of::<CloseDetails>(),
    Listing::of::<OpenFile>(),
    Listing::of::<OpenPage>(),
    Listing::of::<OpenPlan>(),
    Listing::of::<Present>(),
];
/// Page of the workspace.
#[derive(Clone, Copy, Debug, Deserialize, Display, Eq, JsonSchema, PartialEq)]
#[schemars(inline)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
enum PageName {
    About,
    /// Compare algorithm complexity.
    BigO,
    Bot,
    /// Convert metadata between standards.
    Crosswalk,
    /// Charts of the whole portfolio.
    Dashboard,
    Diff,
    /// Find persistent identifiers in text.
    Discover,
    Export,
    Format,
    Geospatial,
    /// Entities and relationships of the loaded activities.
    Graph,
    Home,
    Host,
    /// Check one persistent identifier.
    Inspect,
    Install,
    /// Plans, phases and their network.
    Planning,
    /// Every research activity.
    Portfolio,
    /// The editor with metadata, FAIR and readability checks.
    Review,
    Settings,
    Skills,
    Software,
    /// Tools that agents in the browser can run.
    Webmcp,
}
/// Where a file opens.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq)]
#[schemars(inline)]
#[serde(rename_all = "kebab-case")]
enum Place {
    /// The drawer beside the current page.
    #[default]
    Details,
    /// The editor on the Review page.
    Review,
}
/// Tab of the Planning page.
#[derive(Clone, Copy, Debug, Default, Deserialize, Display, Eq, JsonSchema, PartialEq)]
#[schemars(inline)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
enum PlanningTab {
    #[default]
    Overview,
    Network,
    Phases,
    Search,
}
/// Close the details drawer.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CloseDetails {}
/// Open a loaded file.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OpenFile {
    /// Workspace path of the file.
    path: String,
    /// Where it opens; the details drawer unless stated.
    #[serde(default)]
    place: Place,
}
/// Move to a page.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OpenPage {
    page: PageName,
    /// Tab of the Planning page; ignored elsewhere.
    planning_tab: Option<PlanningTab>,
}
/// Open a plan.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OpenPlan {
    /// Plan or Epic identifier.
    id: String,
    /// Phase identifier to go to.
    phase: Option<String>,
}
/// Present projects or a plan as slides.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Present {
    /// Workspace paths of validated research activities, in slide order.
    #[serde(default)]
    paths: Vec<String>,
    /// Plan or Epic identifier, instead of paths.
    plan: Option<String>,
}
impl Capability for CloseDetails {
    const DESCRIPTION: &'static str = "Close the details drawer.";
    const NAME: CapabilityName = CapabilityName::CloseDetails;
    const READS: bool = false;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        let mut drawer = bench.drawer;
        script::close_details(false);
        drawer.set(None);
        Ok(Outcome::from("The details drawer is closed."))
    }
    fn summary(&self) -> String {
        "Close the details".into()
    }
}
impl Capability for OpenFile {
    const DESCRIPTION: &'static str = "Open a loaded file so the person can see it: in the details drawer, or in the editor on the Review page.";
    const NAME: CapabilityName = CapabilityName::OpenFile;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        bench.file(&self.path).map(|file| {
            bench.select(&file);
            match self.place {
                | Place::Details => {
                    let detail = Detail::file(&file, &bench.workspace.peek());
                    bench.show(detail);
                    Outcome::from(format!("{} is open in the details drawer.", file.path))
                }
                | Place::Review => {
                    bench.go(Route::Page { page: "review".into() });
                    Outcome::from(format!("{} is open in the Review editor.", file.path))
                }
            }
        })
    }
    fn summary(&self) -> String {
        format!("Open {}", self.path)
    }
}
impl Capability for OpenPage {
    const DESCRIPTION: &'static str = "Move the person to a page of the workspace. The next context describes that page.";
    const NAME: CapabilityName = CapabilityName::OpenPage;
    const READS: bool = false;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        bench.go(self.route());
        Ok(Outcome::from(format!("The {} page is open.", self.page)))
    }
    fn summary(&self) -> String {
        format!("Go to {}", self.page)
    }
}
impl OpenPage {
    fn route(&self) -> Route {
        match self.page {
            | PageName::Dashboard => Route::Dashboard { source: String::new() },
            | PageName::Graph => {
                let none = String::new;
                Route::Graph {
                    gkind: none(),
                    gedge: none(),
                    gsel: none(),
                    gsig: none(),
                }
            }
            | PageName::Home => Route::Home {},
            | PageName::Planning => {
                let ptab = self.planning_tab.unwrap_or_default().to_string();
                Route::from(PlanningQuery {
                    ptab,
                    ..PlanningQuery::default()
                })
            }
            | page => Route::Page { page: page.to_string() },
        }
    }
}
impl Capability for OpenPlan {
    const DESCRIPTION: &'static str = "Open a plan or Epic on the Planning page, optionally at one of its phases.";
    const NAME: CapabilityName = CapabilityName::OpenPlan;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        let planning = bench.workspace.peek().planning();
        let plan = planning.portfolio.plans.iter().find(|candidate| candidate.id.to_string() == self.id);
        plan.map(|plan| {
            bench.go(Route::from(PlanningQuery {
                pphase: self.phase.clone().unwrap_or_default(),
                pplan: self.id.clone(),
                ptab: String::new(),
            }));
            let detail = Detail::plan(plan, &bench.workspace.peek());
            bench.show(detail);
            Outcome::from(format!("{} is open: {}.", self.id, plan.title()))
        })
        .ok_or_else(|| format!("No loaded plan has the identifier {}.", self.id))
    }
    fn summary(&self) -> String {
        format!("Open plan {}", self.id)
    }
}
impl Capability for Present {
    const DESCRIPTION: &'static str =
        "Open the dialog that turns validated research activities, or one plan, into a slide presentation. The person picks the look there.";
    const NAME: CapabilityName = CapabilityName::Present;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        let known = |path: &String| bench.workspace.peek().is_validated(path);
        let missing = self.paths.iter().find(|path| !known(path)).cloned();
        let selection = match self.plan {
            | Some(plan) => Some(DeckSelection::Plan(plan)),
            | None => Some(self.paths).filter(|paths| !paths.is_empty()).map(DeckSelection::Projects),
        };
        match (missing, selection) {
            | (None, Some(selection)) => {
                presentations::prompt("the projects Oakley chose", selection);
                Ok(Outcome::from("The presentation dialog is open."))
            }
            | (Some(path), _) => Err(format!("{path} is not a validated research activity. Validate it first.")),
            | (None, None) => Err("Name at least one path, or a plan.".into()),
        }
    }
    fn summary(&self) -> String {
        "Prepare a presentation".into()
    }
}
