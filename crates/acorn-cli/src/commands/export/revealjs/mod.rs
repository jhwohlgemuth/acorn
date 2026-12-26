//! RevealJS presentations of research activities, plans and Epics.
use super::ExportRequest;
use crate::cli::resolve_paths;
use acorn::{
    io::{ApiResult, InputOutput},
    skip,
};
use acorn_core::Severity;
use acorn_export::deck::{
    ActivitySource, Content, Drawing, Extension, ImageData, Notes, Owner, Part, Plugin, Plugins, Presentation, ProjectionOptions, Request, Runtime,
    SavedFile, Template, Theme,
};
use acorn_export::util::constants::{MAX_DECK_BYTES, MAX_PLUGIN_BYTES, MAX_TEMPLATE_BYTES};
use acorn_host::{
    fs::{read_text, read_text_bounded, write_text, SafePath},
    terminal::Label,
};
use acorn_schema::standard::rads::ResearchActivity;
use alloc::collections::BTreeSet;
use color_eyre::eyre::{eyre, Report};
use diagram::Drawer;
use std::{
    fs::{canonicalize, create_dir_all, read},
    path::{absolute, Path, PathBuf},
};
use tracing::info;
use wiki::WikiPath;

mod diagram;
mod wiki;

/// File name of a presentation made from several projects.
const COMBINED_NAME: &str = "acorn-combined";
/// Presentation choices from the command line.
#[derive(Clone, Debug, Default)]
pub(crate) struct DeckOptions {
    /// Built-in plugins allowed; all of them when none.
    pub(crate) builtin: Option<Vec<Plugin>>,
    /// Files of added plugins, in order.
    pub(crate) files: Vec<PathBuf>,
    /// Whether speaker notes are written.
    pub(crate) notes: Notes,
    /// Built-in slide template, or the path of a JSON one; the source's default when none.
    pub(crate) template: Option<String>,
    /// Theme; the template's default when none.
    pub(crate) theme: Option<Theme>,
}
/// One presentation to write.
struct Job {
    /// Folder that source and drawing paths are relative to.
    base: PathBuf,
    content: Content<Part>,
    /// File name without its extension.
    name: String,
    template: Template,
}
/// Research activity records under one folder.
struct Records {
    base: PathBuf,
    paths: Vec<PathBuf>,
}
impl DeckOptions {
    /// The allowed built-in plugins and the added files.
    fn plugins(&self) -> ApiResult<Plugins> {
        let files: ApiResult<Vec<(String, String)>> = self
            .files
            .iter()
            .map(|path| {
                let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                let text = read_text_bounded(path, MAX_PLUGIN_BYTES).map_err(|why| eyre!("Read plugin file {} — {why}", path.display()));
                text.map(|text| (name, text))
            })
            .collect();
        let extension = files.and_then(|files| Extension::supplied(&files).map_err(Report::from));
        extension.map(|extension| Plugins {
            builtin: self
                .builtin
                .as_ref()
                .map_or_else(|| Plugins::default().builtin, |chosen| chosen.iter().copied().collect()),
            extension,
        })
    }
}
impl ExportRequest {
    /// Write one presentation per project, one combined presentation, or one for a plan or Epic.
    pub(super) async fn export_presentations(&self) -> ApiResult<()> {
        let jobs = match (self.path.as_deref().and_then(WikiPath::locate), self.output.as_deref()) {
            | (_, None) => Err(eyre!("Missing output directory for presentation export")),
            | (Some(plan), Some(_)) => {
                let content = plan.content();
                content
                    .and_then(|content| Job::new(plan.base, plan.name, content, &self.deck))
                    .map(|job| vec![job])
            }
            | (None, Some(_)) => match resolve_paths(&self.path, &self.options).await {
                | Ok(paths) => Records::new(self.path.as_deref(), paths).and_then(|records| records.jobs(self.combine, &self.deck)),
                | Err(why) => Err(why),
            },
        };
        // Files that cannot be used stop the export before any diagram is drawn.
        let jobs = self.deck.plugins().and(jobs);
        let output = self.output.clone().unwrap_or_default();
        match jobs {
            | Ok(jobs) => {
                let mut drawer = Drawer::new(self.options.offline, self.chrome_path.clone());
                let mut result = Ok(());
                for job in jobs {
                    if result.is_ok() {
                        result = match self.dry_run {
                            | true => job.preview(&output),
                            | false => job.export(&output, &self.deck, &mut drawer).await,
                        };
                    }
                }
                drawer.close().await;
                result
            }
            | Err(why) => Err(why),
        }
    }
}
impl Job {
    /// Choose the slide template and drop content it does not use, so its diagrams are not drawn.
    fn new(base: PathBuf, name: String, content: Content<Part>, deck: &DeckOptions) -> ApiResult<Self> {
        let kind = content.kind;
        let template = match deck.template.as_deref() {
            | Some(path) if path.ends_with(".json") => {
                let text = read_text_bounded(path, MAX_TEMPLATE_BYTES).map_err(|why| eyre!("Read slide template {path} — {why}"));
                text.and_then(|text| Template::supplied(&text).map_err(Report::from))
            }
            | Some(id) => Template::builtin(id).map_err(Report::from),
            | None => Template::default_for(kind).ok_or_else(|| eyre!("No slide template accepts this source ({kind})")),
        };
        template.and_then(|template| match template.accepts(kind) {
            | true => {
                let content = template.select(content);
                Ok(Self {
                    base,
                    content,
                    name,
                    template,
                })
            }
            | false => {
                let valid = Template::for_source(kind)
                    .into_iter()
                    .map(|valid| valid.id)
                    .collect::<Vec<_>>()
                    .join(", ");
                Err(eyre!(
                    "Slide template {} does not accept this source ({kind}); use one of: {valid}",
                    template.id
                ))
            }
        })
    }
    /// Reuse current saved drawings, and draw and save the others.
    async fn drawings(&self, drawer: &mut Drawer) -> Vec<Drawing> {
        let mut drawings = Vec::new();
        for request in self.content.requests() {
            let drawn = match self.saved(request) {
                | SavedFile::Current(drawing) => Ok(drawing),
                | SavedFile::New(target) | SavedFile::Stale(target) => {
                    let drawn = drawer.draw(request, &target).await;
                    drawn.inspect(|drawing| match self.save(request, drawing) {
                        | Ok(()) => info!("=> {} Diagram {}", Label::output(), drawing.target()),
                        | Err(why) => skip!("Diagram {} is in the presentation but was not saved — {why}", drawing.target()),
                    })
                }
            };
            match drawn {
                | Ok(drawing) => drawings.push(drawing),
                | Err(why) => skip!("Diagram \"{}\" was not drawn — {why}", request.caption),
            }
        }
        drawings
    }
    async fn export(self, output: &Path, deck: &DeckOptions, drawer: &mut Drawer) -> ApiResult<()> {
        let drawings = self.drawings(drawer).await;
        let destination = output.join(format!("{}.html", self.name));
        self.render(&drawings, deck).and_then(|Presentation { html, report }| {
            // The reason a diagram was not drawn is already reported.
            report.iter().filter(|entry| entry.code != "diagram-not-drawn").for_each(|entry| {
                let path = entry.source.as_deref().or(entry.path.as_deref()).unwrap_or(&self.name);
                match entry.severity {
                    | Severity::Info => info!("=> {} {path}: {}", Label::skip(), entry.message),
                    | _ => skip!("{path}: {}", entry.message),
                }
            });
            create_dir_all(output)
                .map_err(Report::from)
                .and_then(|()| write_text(&destination, &html).map_err(Report::from))
                .map(|()| info!("=> {} Presentation {}", Label::output(), destination.display()))
        })
    }
    /// Report what an export would write.
    fn preview(&self, output: &Path) -> ApiResult<()> {
        self.content.requests().into_iter().for_each(|request| match self.saved(request) {
            | SavedFile::Current(_) => {}
            | SavedFile::New(target) => info!("=> {} Would add diagram {target}", Label::dry_run()),
            | SavedFile::Stale(target) => info!("=> {} Would replace diagram {target}", Label::dry_run()),
        });
        let destination = output.join(format!("{}.html", self.name));
        info!("=> {} Would write presentation {}", Label::dry_run(), destination.display());
        Ok(())
    }
    fn render(&self, drawings: &[Drawing], deck: &DeckOptions) -> ApiResult<Presentation> {
        let content = self.content.clone().finish(drawings);
        deck.plugins().and_then(|plugins| {
            self.template
                .arrange(&content)
                .and_then(|slides| slides.to_reveal(&Runtime::embedded(), deck.theme.unwrap_or(slides.theme), deck.notes, &plugins))
                .map_err(Report::from)
        })
    }
    /// Save a drawing beside its source, and list it in the media of the project that owns it.
    fn save(&self, request: &Request, drawing: &Drawing) -> ApiResult<()> {
        let saved = SafePath::new(drawing.target())
            .and_then(|path| path.materialize_under(&self.base))
            .map_err(Report::from)
            .and_then(|path| {
                create_dir_all(SafePath::parent_or_current(&path))
                    .map_err(Report::from)
                    .and_then(|()| write_text(&path, drawing.svg()).map_err(Report::from))
            });
        saved.map(|()| {
            if let Owner::Project(record) = &request.owner {
                let path = self.base.join(record);
                let listed = read_text(&path)
                    .map_err(Report::from)
                    .and_then(|text| request.list_in(&text, drawing).map_err(|why| eyre!("{why}")))
                    .and_then(|text| text.map_or(Ok(()), |text| write_text(&path, &text).map_err(Report::from)));
                if let Err(why) = listed {
                    skip!("Diagram {} was saved but not added to the media of {record} — {why}", drawing.target());
                }
            }
        })
    }
    fn saved(&self, request: &Request) -> SavedFile {
        request.resolve(|target| read_text(self.base.join(target)).ok())
    }
}
impl Records {
    /// Use the folder that holds the selection as the base, so a presentation never names the folders above it.
    fn new(path: Option<&Path>, paths: Vec<PathBuf>) -> ApiResult<Self> {
        let selected = absolute(path.unwrap_or_else(|| Path::new("."))).map_err(Report::from);
        let paths: Result<Vec<PathBuf>, Report> = paths.into_iter().map(|path| absolute(path).map_err(Report::from)).collect();
        selected.and_then(|selected| {
            paths.and_then(|paths| {
                let above = |path: &Path| path.parent().map(Path::to_path_buf);
                let base = match selected.is_file() {
                    | true => above(&selected).and_then(|folder| above(&folder).or(Some(folder))),
                    | false => Some(selected),
                };
                match (paths.is_empty(), base) {
                    | (false, Some(base)) => Ok(Self { base, paths }),
                    | _ => Err(eyre!("No research activity was found to present")),
                }
            })
        })
    }
    /// The record's lead image, when it is a file inside the base folder.
    fn image(&self, record: &Path, activity: &ResearchActivity) -> Option<ImageData> {
        activity.authored_image_url().map(|url| {
            let remote = url.starts_with("http://") || url.starts_with("https://");
            let file = canonicalize(record.with_file_name(&url)).ok();
            let inside = canonicalize(&self.base).ok().zip(file).filter(|(base, file)| file.starts_with(base));
            let small = |file: &PathBuf| file.metadata().is_ok_and(|found| found.len() <= MAX_DECK_BYTES as u64);
            match inside {
                | _ if remote => ImageData::Missing("it is a web address; save the image beside the record".to_string()),
                | None => ImageData::Missing("the file was not found beside the record".to_string()),
                | Some((_, file)) if !small(&file) => ImageData::Missing(format!("it is over {MAX_DECK_BYTES} bytes")),
                | Some((_, file)) => {
                    let data = read(file).map(ImageData::read);
                    data.unwrap_or_else(|error| ImageData::Missing(format!("it could not be read: {error}")))
                }
            }
        })
    }
    fn jobs(self, combine: bool, deck: &DeckOptions) -> ApiResult<Vec<Job>> {
        let read = |path: &PathBuf| {
            ResearchActivity::read(path.clone())
                .map(|activity| (self.relative(path), self.image(path, &activity), activity))
                .map_err(|why| eyre!("Read {} — {why}", path.display()))
        };
        let activities: ApiResult<Vec<(String, Option<ImageData>, ResearchActivity)>> = self.paths.iter().map(read).collect();
        activities.and_then(|activities| {
            let sources: Vec<ActivitySource<'_>> = activities
                .iter()
                .map(|(path, image, activity)| {
                    let source = ActivitySource::new(activity, path.clone());
                    match image {
                        | Some(image) => source.with_image(image.clone()),
                        | None => source,
                    }
                })
                .collect();
            let names: BTreeSet<&str> = sources.iter().map(|source| source.activity.meta.identifier.as_str()).collect();
            let job = |name: &str, sources: &[ActivitySource<'_>]| {
                Content::activities(sources, &ProjectionOptions::default())
                    .map_err(Report::from)
                    .and_then(|content| Job::new(self.base.clone(), name.to_string(), content, deck))
            };
            match combine {
                | true => job(COMBINED_NAME, &sources).map(|job| vec![job]),
                | false if names.len() < sources.len() => Err(eyre!("Two activities share an identifier, so their presentations would share a file")),
                | false => {
                    let separate = sources.iter().map(|source| {
                        let name = &source.activity.meta.identifier;
                        let checked = SafePath::new(name).map_err(Report::from);
                        checked.and_then(|_| job(name, core::slice::from_ref(source)))
                    });
                    separate.collect()
                }
            }
        })
    }
    /// Path of a record from the base folder, with forward slashes.
    fn relative(&self, record: &Path) -> String {
        let relative = record.strip_prefix(&self.base).unwrap_or(record);
        relative.to_string_lossy().replace('\\', "/")
    }
}

#[cfg(test)]
mod tests;
