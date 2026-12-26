//! Presentations of loaded projects, plans and Epics: their content, images and saved diagram drawings.
use crate::presentation::label;
use crate::session::{SuppliedFile, Workspace};
use acorn_core::util::MimeType;
use acorn_core::Diagnostic;
use acorn_export::deck::{ActivitySource, Content, Drawing, ImageData, Owner, Part, PlanSource, ProjectionOptions, Request, SavedFile};
use acorn_schema::planning::Plan;
use acorn_schema::standard::rads::ResearchActivity;
use alloc::collections::{BTreeMap, BTreeSet};
use case::CaseExt;
use data_encoding::BASE64;

/// Longest file name without its extension; `acornDownload` cuts a name at 100 characters.
const MAX_STEM_CHARACTERS: usize = 95;
/// Lead images as `data:` URLs, by record path.
pub type DeckImages = BTreeMap<String, String>;
/// What a presentation is made from.
#[derive(Clone, Debug, PartialEq)]
pub enum DeckSelection {
    /// A plan or Epic, by identifier.
    Plan(String),
    /// Validated research activities, by record path, in slide order.
    Projects(Vec<String>),
}
/// Projects offered for a presentation: their slide order, and which of them are left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SourceOrder {
    left_out: BTreeSet<String>,
    order: Vec<String>,
}
impl DeckSelection {
    /// A presentation's report as lines to read: entries that say the same are one line, which names what they concern
    /// and, among several projects, whose it is.
    pub fn report_lines(&self, report: &[Diagnostic]) -> Vec<String> {
        let projects = match self {
            | Self::Plan(_) => &[],
            | Self::Projects(paths) => paths.as_slice(),
        };
        let owners = |entry: &Diagnostic| {
            let paths = projects.iter().filter(|path| entry.source.as_ref() == Some(*path));
            paths.cloned().collect::<BTreeSet<_>>()
        };
        let found = report.iter().fold(Vec::<(&str, String, BTreeSet<String>)>::new(), |mut found, entry| {
            let subject = subject(entry);
            let known = found
                .iter_mut()
                .find(|(message, other, _)| *message == entry.message && *other == subject);
            match known {
                | Some((.., paths)) => paths.extend(owners(entry)),
                | None => found.push((&entry.message, subject, owners(entry))),
            }
            found
        });
        let start = Vec::<(&str, Vec<String>, BTreeSet<String>)>::new();
        let lines = found.into_iter().fold(start, |mut lines, (message, subject, paths)| {
            let known = lines.iter_mut().find(|(other, _, owners)| *other == message && *owners == paths);
            match known {
                | Some((_, subjects, _)) => subjects.push(subject),
                | None => lines.push((message, vec![subject], paths)),
            }
            lines
        });
        let count = projects.len();
        lines
            .into_iter()
            .map(|(message, subjects, paths)| {
                let subjects = subjects.into_iter().filter(|subject| !subject.is_empty()).collect::<Vec<_>>();
                let line = match subjects.as_slice() {
                    | [] => message.to_string(),
                    | subjects => format!("{}: {message}", subjects.join(", ")),
                };
                match (paths.len(), paths.first()) {
                    | (1, Some(path)) if count > 1 => format!("{line} ({path})"),
                    | (shown, Some(_)) if count > 1 && shown == count => format!("{line} (all {count} projects)"),
                    | (shown, Some(_)) if count > 1 => format!("{line} ({shown} of {count} projects)"),
                    | _ => line,
                }
            })
            .collect()
    }
}
impl SourceOrder {
    /// Every path, included and in the order given.
    pub fn new(order: Vec<String>) -> Self {
        Self {
            left_out: BTreeSet::new(),
            order,
        }
    }
    /// Put a left-out path back where it was.
    pub fn include(&mut self, path: &str) {
        self.left_out.remove(path);
    }
    /// Paths in the presentation, in slide order.
    pub fn included(&self) -> Vec<String> {
        self.order.iter().filter(|path| !self.left_out.contains(*path)).cloned().collect()
    }
    /// Leave a path out; its place is kept in case it comes back.
    pub fn leave_out(&mut self, path: &str) {
        if self.order.iter().any(|known| known == path) {
            self.left_out.insert(path.to_owned());
        }
    }
    /// Paths left out, in slide order.
    pub fn left_out(&self) -> Vec<String> {
        self.order.iter().filter(|path| self.left_out.contains(*path)).cloned().collect()
    }
    /// Move the included path at `from` so that it is the included path at `to`; positions past the end change nothing.
    pub fn shift(&mut self, from: usize, to: usize) {
        let included = self.included();
        let target = included.get(to).filter(|_| from != to);
        if let (Some(moved), Some(replaced)) = (included.get(from), target) {
            self.order.retain(|path| path != moved);
            let place = self.order.iter().position(|path| path == replaced).unwrap_or(self.order.len());
            let place = if from < to { place.saturating_add(1) } else { place };
            self.order.insert(place.min(self.order.len()), moved.clone());
        }
    }
}
impl Workspace {
    /// A validated activity that has not changed since its check, matching what Export accepts.
    fn deck_activity(&self, path: &str) -> Result<ResearchActivity, String> {
        self.activities()
            .into_iter()
            .find(|(file, _)| file.path == path)
            .ok_or_else(|| format!("Validate {path} before creating a presentation"))
            .and_then(|(_, value)| serde_json::from_value(value.clone()).map_err(|error| format!("{path} could not be read: {error}")))
    }
    /// Project a selection into slide content; an image missing from `images` leaves a labelled placeholder.
    pub fn deck_content(&self, selection: &DeckSelection, images: &DeckImages) -> Result<Content<Part>, String> {
        let options = ProjectionOptions::default();
        match selection {
            | DeckSelection::Plan(id) => {
                let portfolio = self.planning().portfolio;
                let plan = portfolio.plans.iter().find(|plan| plan.id.as_str() == id);
                plan.ok_or_else(|| "The plan is no longer loaded".to_string()).and_then(|plan| {
                    let prefix = self.deck_prefix(plan);
                    let owned = plan.assets.iter().filter(|asset| asset.kind == MimeType::Pikchr);
                    let diagrams: Vec<(String, String)> = owned
                        .filter_map(|asset| {
                            let path = format!("{prefix}{}/{}", plan.root, asset.path);
                            self.text(&path).map(|text| (asset.path.clone(), text))
                        })
                        .collect();
                    let source = PlanSource {
                        diagrams: &diagrams,
                        plan,
                        portfolio: &portfolio,
                    };
                    Content::planning(&source, &options).map_err(|error| error.to_string())
                })
            }
            | DeckSelection::Projects(paths) => {
                let activities: Result<Vec<(&String, ResearchActivity)>, String> = paths
                    .iter()
                    .map(|path| self.deck_activity(path).map(|activity| (path, activity)))
                    .collect();
                activities.and_then(|activities| {
                    let sources: Vec<ActivitySource<'_>> = activities
                        .iter()
                        .map(|(path, activity)| {
                            let source = ActivitySource::new(activity, path.as_str());
                            match activity.authored_image_url() {
                                | Some(_) => source.with_image(image(images.get(*path))),
                                | None => source,
                            }
                        })
                        .collect();
                    Content::activities(&sources, &options).map_err(|error| error.to_string())
                })
            }
        }
    }
    /// Loaded lead images of a selection, as the workspace stores them, by record path.
    pub fn deck_images(&self, selection: &DeckSelection) -> DeckImages {
        let paths = match selection {
            | DeckSelection::Plan(_) => &[],
            | DeckSelection::Projects(paths) => paths.as_slice(),
        };
        self.activities()
            .into_iter()
            .filter(|(file, _)| paths.contains(&file.path))
            .filter_map(|(file, value)| {
                let activity = serde_json::from_value::<ResearchActivity>(value.clone()).ok();
                let reference = activity.and_then(|activity| activity.authored_image_url());
                let image = reference.and_then(|reference| self.record_image(&file.path, &reference));
                image.map(|content| (file.path.clone(), content))
            })
            .collect()
    }
    /// File name of a selection's presentation.
    pub fn deck_name(&self, selection: &DeckSelection) -> String {
        let name = match selection {
            | DeckSelection::Plan(id) => {
                let plans = self.planning().portfolio.plans;
                let path = plans.into_iter().find(|plan| plan.id.as_str() == id).map(|plan| plan.path);
                path.map(|path| {
                    let stem = path.strip_suffix("/index.md").or_else(|| path.strip_suffix(".md")).unwrap_or(&path);
                    stem.replace('/', "-")
                })
            }
            | DeckSelection::Projects(paths) => match paths.as_slice() {
                | [path] => self.deck_activity(path).ok().map(|activity| activity.meta.identifier),
                | _ => Some("acorn-combined".to_string()),
            },
        };
        let safe = |letter: char| letter.is_ascii_alphanumeric() || ['.', '_', '-'].contains(&letter);
        let stem: String = name
            .unwrap_or_default()
            .chars()
            .map(|letter| if safe(letter) { letter } else { '_' })
            .take(MAX_STEM_CHARACTERS)
            .collect();
        let stem = if stem.is_empty() { "presentation" } else { stem.as_str() };
        format!("{stem}.html")
    }
    /// Workspace folder of the repository that holds a plan, ending in `/`; empty for local files.
    fn deck_prefix(&self, plan: &Plan) -> String {
        let bucket = plan.bucket.as_ref().map(|bucket| bucket.name.as_str());
        bucket
            .filter(|name| self.buckets.contains_key(*name))
            .map(|name| format!("{name}/"))
            .unwrap_or_default()
    }
    /// Where a drawing of this selection is, or goes, in the workspace.
    pub fn deck_saved(&self, selection: &DeckSelection, request: &Request) -> SavedFile {
        let prefix = self.drawing_prefix(selection);
        request.resolve(|target| self.text(&format!("{prefix}{target}")))
    }
    /// Folder that drawing targets are relative to: project targets already are workspace paths.
    fn drawing_prefix(&self, selection: &DeckSelection) -> String {
        match selection {
            | DeckSelection::Plan(id) => {
                let plans = self.planning().portfolio.plans;
                let plan = plans.iter().find(|plan| plan.id.as_str() == id);
                plan.map(|plan| self.deck_prefix(plan)).unwrap_or_default()
            }
            | DeckSelection::Projects(_) => String::new(),
        }
    }
    fn text(&self, path: &str) -> Option<String> {
        let file = self.files.iter().find(|file| file.path == path);
        file.map(|file| file.content.to_string())
    }
    /// Save a drawing with the project or plan that owns its source, and list it in a project's media.
    ///
    /// The second value says why a project's media could not list it.
    pub fn with_drawing(&self, selection: &DeckSelection, request: &Request, drawing: &Drawing) -> Result<(Self, Option<String>), String> {
        let saved = self.with_file(SuppliedFile {
            path: format!("{}{}", self.drawing_prefix(selection), drawing.target()),
            content: drawing.svg().into(),
        });
        saved.and_then(|saved| match &request.owner {
            | Owner::Plan { .. } => Ok((saved, None)),
            | Owner::Project(record) => {
                let text = saved.text(record).ok_or_else(|| "the record is no longer loaded".to_string());
                match text.and_then(|text| request.list_in(&text, drawing)) {
                    | Ok(Some(text)) => {
                        let updated = SuppliedFile {
                            path: record.clone(),
                            content: text.into(),
                        };
                        saved.with_file(updated).map(|next| (next, None))
                    }
                    | Ok(None) => Ok((saved, None)),
                    | Err(reason) => {
                        let warning = format!("{} was saved but not added to the media of {record}: {reason}", drawing.target());
                        Ok((saved, Some(warning)))
                    }
                }
            }
        })
    }
}
/// Decode a stored image, or say why it cannot be shown.
fn image(content: Option<&String>) -> ImageData {
    let encoded = content.map(|content| content.split_once(";base64,").map(|(_, data)| data).unwrap_or_default());
    match encoded {
        | None => ImageData::Missing("load the image from the same source as the record".to_string()),
        | Some(encoded) => {
            let data = BASE64.decode(encoded.as_bytes()).map(ImageData::read);
            data.unwrap_or_else(|_| ImageData::Missing("its saved copy is damaged; load it again".to_string()))
        }
    }
}
/// What a report entry concerns, as people write it; empty when its message already says so.
fn subject(entry: &Diagnostic) -> String {
    let path = entry.path.as_deref().filter(|_| entry.code != "image-missing").unwrap_or_default();
    let name = path.strip_prefix("meta.").unwrap_or(path);
    let name = match name {
        | "raid" => label(name).to_string(),
        | "ror" | "swhid" => name.to_uppercase(),
        | _ if name.is_empty() || name.starts_with(char::is_uppercase) => name.to_string(),
        | _ => name.to_snake().replace('_', " ").to_capitalized(),
    };
    let named = entry.message.to_lowercase().contains(&name.to_lowercase());
    if named {
        String::new()
    } else {
        name
    }
}
/// Plugin files with more added: a file with a known name takes that file's place, and others follow in the order given.
pub fn with_files(files: &[(String, String)], added: Vec<(String, String)>) -> Vec<(String, String)> {
    added.into_iter().fold(files.to_vec(), |mut files, (name, text)| {
        match files.iter_mut().find(|(known, _)| *known == name) {
            | Some((_, earlier)) => *earlier = text,
            | None => files.push((name, text)),
        }
        files
    })
}

#[cfg(test)]
mod tests;
