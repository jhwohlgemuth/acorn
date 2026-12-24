//! Presentations of loaded projects, plans and Epics: their content, images and saved diagram drawings.
use crate::session::{SuppliedFile, Workspace};
use acorn_core::util::MimeType;
use acorn_export::deck::{ActivitySource, Content, Drawing, ImageData, Owner, Part, PlanSource, ProjectionOptions, Raster, Request, SavedFile};
use acorn_schema::planning::Plan;
use acorn_schema::standard::rads::ResearchActivity;
use alloc::collections::BTreeMap;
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
                let image = self.document_image(&file.path, value).ok().flatten();
                image.map(|(_, content)| (file.path.clone(), content))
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
            let raster = BASE64.decode(encoded.as_bytes()).ok().and_then(Raster::new).map(ImageData::Raster);
            raster.unwrap_or_else(|| ImageData::Missing("it is not a PNG, JPEG or WebP image".to_string()))
        }
    }
}

#[cfg(test)]
mod tests;
