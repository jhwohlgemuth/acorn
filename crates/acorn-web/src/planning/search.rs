//! Planning Search: match case, regular expression and whole word search across plans, phases, sections, adjacent
//! documents, tags, packages, repositories and asset paths.
//!
//! Results follow the authoritative plan queue; within a plan they follow front matter in [`Field`] order, the entrypoint
//! Markdown in line order, each adjacent document and then each asset. The first [`MATCH_LIMIT`] matches are therefore
//! stable for the same files, query and filters. Each match opens its plan's details; asset matches show an image or
//! format thumbnail.
use super::detail::OpenPlanDetail;
use super::overview::{provenance, queue};
use super::{file_format, noun, use_shown_planning};
use crate::page_settings::{SectionSettings, SettingsSection};
use crate::ui::Icon;
use acorn_core::util::{stable_deduplicate, MimeType};
use acorn_schema::planning::{Phase, Plan, Portfolio};
use acorn_web::search::ui::SearchField;
use acorn_web::search::{SearchOptions, SearchPattern};
use acorn_web::session::{FileMode, FileSet, Workspace};
use alloc::borrow::Cow;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::rc::Rc;
use dioxus::prelude::*;
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};
use strum::{EnumIter, IntoEnumIterator};

/// Characters of context drawn on each side of a highlighted match.
const CONTEXT: usize = 48;
/// Matches collected before the search stops and reports that more exist.
pub(crate) const MATCH_LIMIT: usize = 5_000;
/// Longest highlighted match drawn, in characters.
const MATCH_WIDTH: usize = 120;
/// Longest accepted query, in characters.
pub(crate) const QUERY_LIMIT: usize = 256;
/// Results drawn at once; the count still reports every collected match.
pub(crate) const RESULT_LIMIT: usize = 200;
/// Where a match was found, in per-plan result order; [`Field::name`] is the stable filter value.
#[derive(Clone, Copy, Debug, Deserialize, EnumIter, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Field {
    /// Plan or Epic title.
    Title,
    /// Front matter description.
    Description,
    /// Bucket-relative entrypoint or adjacent document path.
    Path,
    /// Bucket name and repository locator.
    Repository,
    /// Front matter tag.
    Tag,
    /// Front matter package.
    Package,
    /// Markdown heading outside a phase.
    Heading,
    /// Entrypoint Markdown outside headings and phases.
    Section,
    /// Phase heading or body line.
    Phase,
    /// Adjacent Markdown document line.
    Document,
    /// Bucket-relative asset path.
    Asset,
}
/// Why a query cannot run.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Problem {
    /// The regular expression does not compile.
    Regex(String),
    /// The query is longer than [`QUERY_LIMIT`] characters.
    TooLong,
}
/// Adjacent document text by bucket name and bucket-relative path, read from bounded `.wiki` Markdown.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Corpus(BTreeMap<(Option<String>, String), String>);
/// Result filters applied before matching, so limits count only kept matches.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct Filters {
    /// Keep only matches from this source.
    pub(crate) field: Option<Field>,
    /// Keep only files of these types, as [`MimeType`] reads their extension; `None` keeps every type and an empty list keeps none.
    pub(crate) file_types: Option<Vec<MimeType>>,
    /// Keep only files whose bucket-relative path contains this text, ignoring case.
    pub(crate) path: String,
}
/// One match with its plan, optional phase and drawn context.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Hit<'a> {
    /// Source of the matching text.
    pub(crate) field: Field,
    /// One-based line in [`Hit::path`]; front matter and paths have none.
    pub(crate) line: Option<usize>,
    /// Bucket-relative file path.
    pub(crate) path: Rc<str>,
    /// Phase that owns the matching line.
    pub(crate) phase: Option<&'a Phase>,
    /// Plan or Epic that owns the match.
    pub(crate) plan: &'a Plan,
    /// Bounded text around the first highlighted occurrence.
    pub(crate) snippet: Snippet,
}
/// Matches in result order, at most [`MATCH_LIMIT`].
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Results<'a> {
    /// Kept matches.
    pub(crate) hits: Vec<Hit<'a>>,
    /// Whether more than [`MATCH_LIMIT`] matches exist.
    pub(crate) more: bool,
    /// Adjacent documents with no readable text, such as files over the planning document limit.
    pub(crate) skipped: Vec<String>,
}
/// Matching text split around its first highlighted occurrence; clipped ends carry an ellipsis.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Snippet {
    /// Text after the occurrence.
    pub(crate) after: String,
    /// Text before the occurrence.
    pub(crate) before: String,
    /// The highlighted occurrence; empty when it cannot be located, such as an empty regular expression match.
    pub(crate) matched: String,
}
/// One searchable piece of text before matching.
struct Unit<'a> {
    field: Field,
    line: Option<usize>,
    path: Rc<str>,
    phase: Option<&'a Phase>,
    plan: &'a Plan,
    text: Cow<'a, str>,
}
impl Corpus {
    /// Readable `.wiki` Markdown from the workspace, keyed like plan identities so buckets stay apart.
    pub(crate) fn new(workspace: &Workspace) -> Self {
        Self(
            workspace
                .planning_input(FileMode::Read)
                .into_iter()
                .filter_map(|file| file.text.map(|text| ((file.bucket.map(|bucket| bucket.name), file.path), text)))
                .collect(),
        )
    }
    fn text(&self, plan: &Plan, path: &str) -> Option<&str> {
        let bucket = plan.bucket.as_ref().map(|bucket| bucket.name.clone());
        self.0.get(&(bucket, path.to_owned())).map(String::as_str)
    }
}
impl Field {
    /// Visible singular label.
    pub(crate) fn label(self) -> &'static str {
        match self {
            | Self::Asset => "Asset",
            | Self::Description => "Description",
            | Self::Document => "Document",
            | Self::Heading => "Heading",
            | Self::Package => "Package",
            | Self::Path => "Path",
            | Self::Phase => "Phase",
            | Self::Repository => "Repository",
            | Self::Section => "Section",
            | Self::Tag => "Tag",
            | Self::Title => "Title",
        }
    }
    /// Stable filter value and `data-field` attribute.
    pub(crate) fn name(self) -> &'static str {
        match self {
            | Self::Asset => "asset",
            | Self::Description => "description",
            | Self::Document => "document",
            | Self::Heading => "heading",
            | Self::Package => "package",
            | Self::Path => "path",
            | Self::Phase => "phase",
            | Self::Repository => "repository",
            | Self::Section => "section",
            | Self::Tag => "tag",
            | Self::Title => "title",
        }
    }
}
impl Filters {
    fn keeps(&self, unit: &Unit<'_>) -> bool {
        let field = self.field.is_none_or(|wanted| unit.field == wanted);
        let kind = self
            .file_types
            .as_ref()
            .is_none_or(|wanted| file_type(&unit.path).is_some_and(|kind| wanted.contains(&kind)));
        let path = unit.path.to_lowercase().contains(self.path.trim().to_lowercase().as_str());
        field && kind && path
    }
}
impl Hit<'_> {
    /// `path:line`, or the path alone.
    pub(crate) fn location(&self) -> String {
        self.line.map_or_else(|| self.path.to_string(), |line| format!("{}:{line}", self.path))
    }
    /// Image source for an asset match that is a loaded raster or SVG image; other matches have none.
    pub(crate) fn thumbnail(&self, workspace: &Workspace) -> Option<String> {
        let prefix = format!("{}/", self.plan.root);
        let relative = (self.field == Field::Asset).then(|| self.path.strip_prefix(prefix.as_str())).flatten();
        relative
            .and_then(|relative| super::detail::file(workspace, self.plan, relative))
            .and_then(|stored| workspace.image_src(&stored.path))
    }
}
impl Results<'_> {
    /// Distinct plans and Epics among the collected matches.
    pub(crate) fn plans(&self) -> usize {
        self.hits.iter().map(|hit| hit.plan.id.as_str()).collect::<BTreeSet<_>>().len()
    }
}
impl<'a> Unit<'a> {
    /// One searchable line or value of a plan, sharing the plan's path.
    fn new(plan: &'a Plan, field: Field, path: &Rc<str>, line: Option<usize>, phase: Option<&'a Phase>, text: Cow<'a, str>) -> Self {
        Self {
            field,
            line,
            path: Rc::clone(path),
            phase,
            plan,
            text,
        }
    }
}
/// Adjacent documents: their path, then each line.
fn documents<'a>(plan: &'a Plan, corpus: &'a Corpus) -> Vec<Unit<'a>> {
    plan.documents
        .iter()
        .flat_map(|document| {
            let path: Rc<str> = Rc::from(format!("{}/{document}", plan.root));
            let named = Unit::new(plan, Field::Path, &path, None, None, Cow::Owned(path.to_string()));
            let lines = corpus.text(plan, &path).into_iter().flat_map(str::lines).enumerate().map({
                let path = Rc::clone(&path);
                move |(index, text)| Unit::new(plan, Field::Document, &path, Some(index.saturating_add(1)), None, Cow::Borrowed(text))
            });
            [named].into_iter().chain(lines).collect::<Vec<_>>()
        })
        .collect()
}
/// Lines with their zero-based index and whether a code fence contains them.
fn fenced(body: &str) -> Vec<(usize, bool, &str)> {
    body.split('\n')
        .enumerate()
        .scan(false, |inside, (index, text)| {
            let marker = text.trim_start().starts_with("```") || text.trim_start().starts_with("~~~");
            let fenced = *inside || marker;
            *inside = *inside != marker;
            Some((index, fenced, text))
        })
        .collect()
}
/// File type of a path's extension; extensionless paths have none.
fn file_type(path: &str) -> Option<MimeType> {
    Some(MimeType::from(path)).filter(|kind| !kind.is_unknown())
}
/// Icon for a file type's family: documents, code and data formats, tables, images, diagrams, models or archives.
fn file_type_icon(kind: &MimeType) -> &'static str {
    match kind {
        | MimeType::Cff
        | MimeType::Json
        | MimeType::Jsonc
        | MimeType::JsonLines
        | MimeType::LdJson
        | MimeType::RdfXml
        | MimeType::Rhai
        | MimeType::Ron
        | MimeType::Rust
        | MimeType::Sbom
        | MimeType::Toml
        | MimeType::Turtle
        | MimeType::Yaml
        | MimeType::Zon => "code",
        | MimeType::Csv | MimeType::Excel | MimeType::Ods | MimeType::Parquet => "chart",
        | MimeType::Gguf | MimeType::ModelCard | MimeType::Onnx | MimeType::Pytorch | MimeType::Safetensors => "bot",
        | MimeType::Gzip | MimeType::SevenZip | MimeType::Tar | MimeType::Zip | MimeType::Zstd => "folder-open",
        | MimeType::Jpeg | MimeType::Png | MimeType::Svg | MimeType::Webp => "image",
        | MimeType::Epub | MimeType::Markdown | MimeType::Pdf | MimeType::Text => "book",
        | MimeType::Pikchr => "graph",
        | _ => "file",
    }
}
/// Vendored brand mark for a file type, where `docs/src/_assets/logos` has one.
fn file_type_logo(kind: &MimeType) -> Option<Asset> {
    match kind {
        | MimeType::Json | MimeType::Jsonc | MimeType::JsonLines => Some(asset!("/assets/generated/logos/json.svg")),
        | MimeType::LdJson => Some(asset!("/assets/generated/logos/json-ld.svg")),
        | MimeType::Gzip | MimeType::SevenZip | MimeType::Tar | MimeType::Zip | MimeType::Zstd => Some(asset!("/assets/generated/logos/archive.svg")),
        | MimeType::Markdown => Some(asset!("/assets/generated/logos/markdown.svg")),
        | MimeType::Pdf => Some(asset!("/assets/generated/logos/adobe.svg")),
        | MimeType::Pytorch => Some(asset!("/assets/generated/logos/pytorch.svg")),
        | MimeType::Rust => Some(asset!("/assets/generated/logos/rust.svg")),
        | MimeType::Safetensors => Some(asset!("/assets/generated/logos/hugging-face.svg")),
        | MimeType::Svg => Some(asset!("/assets/generated/logos/svg.svg")),
        | MimeType::Toml => Some(asset!("/assets/generated/logos/toml.svg")),
        | MimeType::Yaml => Some(asset!("/assets/generated/logos/yaml.svg")),
        | MimeType::Zon => Some(asset!("/assets/generated/logos/zig.svg")),
        | _ => None,
    }
}
/// Distinct types of every searchable file, ordered by canonical file type, for the file type filter.
pub(crate) fn file_types(portfolio: &Portfolio) -> Vec<MimeType> {
    portfolio
        .plans
        .iter()
        .flat_map(|plan| {
            [plan.path.as_str()]
                .into_iter()
                .chain(plan.documents.iter().map(String::as_str))
                .chain(plan.assets.iter().map(|asset| asset.path.as_str()))
                .filter_map(file_type)
                .collect::<Vec<_>>()
        })
        .map(|kind| (kind.file_type(), kind))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect()
}
/// Front matter values that apply to the whole plan.
fn front<'a>(plan: &'a Plan, path: &Rc<str>) -> Vec<Unit<'a>> {
    let front = &plan.frontmatter;
    let repository = plan.bucket.as_ref().map(|bucket| match &bucket.source {
        | Some(source) => format!("{} · {}", bucket.name, source.locator()),
        | None => bucket.name.clone(),
    });
    let listed = |values: &'a Option<Vec<String>>, field: Field| {
        stable_deduplicate(values.iter().flatten())
            .into_iter()
            .map(move |value| Unit::new(plan, field, path, None, None, Cow::Borrowed(value.as_str())))
    };
    [
        Some(Unit::new(plan, Field::Title, path, None, None, Cow::Borrowed(plan.title()))),
        (!front.description.is_empty()).then(|| Unit::new(plan, Field::Description, path, None, None, Cow::Borrowed(front.description.as_str()))),
        Some(Unit::new(plan, Field::Path, path, None, None, Cow::Owned(path.to_string()))),
        repository.map(|text| Unit::new(plan, Field::Repository, path, None, None, Cow::Owned(text))),
    ]
    .into_iter()
    .flatten()
    .chain(listed(&front.tags, Field::Tag))
    .chain(listed(&front.package, Field::Package))
    .collect()
}
/// Regular expression locating the first highlighted occurrence; literal terms are escaped alternatives.
fn highlighter(query: &str, options: SearchOptions) -> Option<Regex> {
    let terms = query.split_whitespace().map(regex::escape).collect::<Vec<_>>().join("|");
    let source = if options.regex { query.to_owned() } else { terms };
    let bounded = if options.whole_word && !source.is_empty() {
        format!(r"\b(?:{source})\b")
    } else {
        source
    };
    let blank = query.trim().is_empty();
    RegexBuilder::new(&bounded)
        .case_insensitive(!options.case_sensitive)
        .build()
        .ok()
        .filter(|_| !blank)
}
/// Entrypoint Markdown by line: section headings, then each body line as a phase, heading or section line.
fn markdown<'a>(plan: &'a Plan, path: &Rc<str>) -> Vec<Unit<'a>> {
    plan.sections
        .iter()
        .flat_map(|section| {
            let headed = !section.heading.is_empty();
            let first = if headed { section.line.saturating_add(1) } else { section.line };
            let heading = headed.then(|| {
                Unit::new(
                    plan,
                    Field::Heading,
                    path,
                    Some(section.line),
                    None,
                    Cow::Borrowed(section.heading.as_str()),
                )
            });
            let lines = fenced(&section.body);
            let starts: Vec<&str> = lines.iter().map(|(_, _, text)| *text).collect();
            let body = lines.into_iter().map(move |(index, fenced, text)| {
                let line = first.saturating_add(index);
                let phase = owner(plan, &starts, first, line);
                let field = match phase {
                    | Some(_) => Field::Phase,
                    | None if !fenced && text.trim_start().starts_with('#') => Field::Heading,
                    | None => Field::Section,
                };
                Unit::new(plan, field, path, Some(line), phase, Cow::Borrowed(text))
            });
            heading.into_iter().chain(body).collect::<Vec<_>>()
        })
        .collect()
}
/// Phase in the same section whose heading or body contains a one-based entrypoint line.
///
/// `lines` are the section body lines starting at one-based line `first`.
/// A `## ` phase body follows its heading line, while a list phase body begins with the item line itself.
fn owner<'a>(plan: &'a Plan, lines: &[&str], first: usize, line: usize) -> Option<&'a Phase> {
    plan.phases
        .iter()
        .filter(|phase| first <= phase.line && phase.line <= line)
        .max_by_key(|phase| phase.line)
        .filter(|phase| {
            let start = lines.get(phase.line.saturating_sub(first)).copied().unwrap_or_default();
            let item = usize::from(!start.starts_with("## "));
            let span = phase.body.split('\n').count().saturating_sub(item);
            line <= phase.line.saturating_add(span)
        })
}
/// Search the portfolio; a blank query finds nothing and an invalid or overlong query is a [`Problem`].
pub(crate) fn search<'a>(
    portfolio: &'a Portfolio,
    corpus: &'a Corpus,
    query: &str,
    options: SearchOptions,
    filters: &Filters,
) -> Result<Results<'a>, Problem> {
    let too_long = query.chars().count() > QUERY_LIMIT;
    let compiled = match too_long {
        | true => Err(Problem::TooLong),
        | false => SearchPattern::with_options(query, options).map_err(Problem::Regex),
    };
    compiled.map(|pattern| {
        let blank = query.trim().is_empty();
        let marker = highlighter(query, options);
        let collected = queue(portfolio)
            .into_iter()
            .filter(|_| !blank)
            .flat_map(|row| units(row.plan, corpus))
            .filter(|unit| filters.keeps(unit) && pattern.matches_terms(&unit.text))
            .take(MATCH_LIMIT.saturating_add(1))
            .map(|unit| Hit {
                snippet: snippet(&unit.text, marker.as_ref()),
                field: unit.field,
                line: unit.line,
                path: unit.path,
                phase: unit.phase,
                plan: unit.plan,
            })
            .collect::<Vec<_>>();
        let more = collected.len() > MATCH_LIMIT;
        Results {
            hits: collected.into_iter().take(MATCH_LIMIT).collect(),
            more,
            skipped: if blank { Vec::new() } else { unsearched(portfolio, corpus) },
        }
    })
}
/// Search tab; the query, toggles and filters live in the Planning page so result links keep them.
#[component]
pub(crate) fn Search(settings: SectionSettings, query: Signal<String>, options: Signal<SearchOptions>, filters: Signal<Filters>) -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let planning = use_shown_planning();
    let files = use_context::<Memo<FileSet>>();
    let corpus = use_memo(move || Corpus::new(&files.read()));
    let mut filters = filters;
    let mut query = query;
    let mut options = options;
    let projection = planning.read();
    let documents = corpus.read();
    let snapshot = workspace.read();
    let portfolio = &projection.portfolio;
    let chosen = filters();
    let text = query();
    let outcome = search(portfolio, &documents, &text, options(), &chosen);
    let regex_error = match &outcome {
        | Ok(_) | Err(Problem::TooLong) => None,
        | Err(Problem::Regex(error)) => Some(error.clone()),
    };
    let blank = text.trim().is_empty();
    let pristine = text.is_empty() && options() == SearchOptions::default() && chosen == Filters::default();
    let kinds = file_types(portfolio);
    let pressed = |kind: &MimeType| chosen.file_types.as_ref().is_none_or(|wanted| wanted.contains(kind));
    let toggles: Vec<(String, &'static str, Option<Asset>, bool, MimeType)> = kinds
        .iter()
        .map(|kind| (kind.file_type(), file_type_icon(kind), file_type_logo(kind), pressed(kind), kind.clone()))
        .collect();
    let every_type = chosen.file_types.is_none();
    let all_kinds = kinds.clone();
    let plan_count = portfolio.plans.len();
    rsx! {
        if portfolio.plans.is_empty() {
            super::EmptyPlanning { icon: "search" }
        } else {
            SettingsSection { settings, class: "tool-settings planning-settings planning-search-settings", open: true, resettable: false,
                div { class: "planning-search", role: "search", "aria-label": "Planning search",
                    SearchField { label: "Search planning", placeholder: "Titles, phases, sections, documents, tags, packages or paths…", query, options, error: regex_error }
                    div { class: "planning-search-filters",
                        label { class: "field", span { "Source" }
                            select { value: chosen.field.map(Field::name).unwrap_or_default(), onchange: move |event| { let value = event.value(); filters.with_mut(|current| current.field = Field::iter().find(|field| field.name() == value)); },
                                option { value: "", "All sources" }
                                for field in Field::iter() { option { value: field.name(), selected: chosen.field == Some(field), "{field.label()}" } }
                            }
                        }
                        div { class: "field planning-file-types",
                            span { id: "planning-file-type-label", "File type" }
                            div { class: "file-type-bar", role: "group", "aria-labelledby": "planning-file-type-label",
                                button { r#type: "button", class: "file-type-toggle", title: if every_type { "Clear every file type" } else { "Select every file type" }, "aria-pressed": "{every_type}",
                                    onclick: move |_| filters.with_mut(|current| current.file_types = every_type.then(Vec::new)),
                                    Icon { name: "file" } "All"
                                }
                                for (name, icon, logo, pressed, kind) in toggles {
                                    button { key: "{name}", r#type: "button", class: "file-type-toggle", "data-file-type": "{name}", title: if pressed { "Leave out .{name} files" } else { "Include .{name} files" }, "aria-pressed": "{pressed}",
                                        onclick: {
                                            let all_kinds = all_kinds.clone();
                                            move |_| filters.with_mut(|current| current.file_types = toggled(current.file_types.take(), &kind, &all_kinds))
                                        },
                                        match logo {
                                            | Some(logo) => rsx! { img { class: "file-type-logo", src: logo, alt: "", width: "16", height: "16" } },
                                            | None => rsx! { Icon { name: icon } },
                                        }
                                        ".{name}"
                                    }
                                }
                            }
                        }
                        label { class: "field", span { "Path contains" }
                            input { r#type: "text", value: chosen.path.clone(), placeholder: "project/.wiki/…", spellcheck: "false", oninput: move |event| { let value = event.value(); filters.with_mut(|current| current.path = value); } }
                        }
                    }
                    div { class: "planning-search-reset",
                        button { r#type: "button", disabled: pristine, title: if pristine { "Nothing to reset" } else { "Clear the query, search options and filters" },
                            onclick: move |_| { query.set(String::new()); options.set(SearchOptions::default()); filters.set(Filters::default()); },
                            Icon { name: "reset" } "Reset"
                        }
                    }
                }
            }
            match outcome {
                | Ok(results) => {
                    let total = results.hits.len();
                    let plans = results.plans();
                    let count = match (results.more, total > RESULT_LIMIT) {
                        | (true, _) => format!("More than {MATCH_LIMIT} matches; showing the first {RESULT_LIMIT}. Refine the query or filters."),
                        | (false, true) => format!("{total} matches in {plans} {}; showing the first {RESULT_LIMIT}. Refine the query or filters.", noun(plans, "plan", "plans")),
                        | (false, false) => format!("{total} {} in {plans} {}", noun(total, "match", "matches"), noun(plans, "plan", "plans")),
                    };
                    rsx! {
                        if blank {
                            p { class: "muted planning-search-idle", "Search {plan_count} {noun(plan_count, \"plan or Epic\", \"plans and Epics\")}: titles, descriptions, headings, phases, sections, adjacent documents, tags, packages, repositories and asset paths." }
                        } else {
                            p { class: "planning-count", role: "status", "{count}" }
                            if !results.skipped.is_empty() {
                                {
                                    let skipped = format!("{} adjacent {} not searched because {} unreadable or over the planning document limit: {}", results.skipped.len(), noun(results.skipped.len(), "document was", "documents were"), noun(results.skipped.len(), "it is", "they are"), results.skipped.join(", "));
                                    rsx! { super::Warnings { label: "Search warnings", items: vec![(skipped.clone(), skipped)] } }
                                }
                            }
                            if total == 0 { p { class: "muted", "No matches for the current query and filters." } }
                            ol { class: "planning-search-results", "aria-label": "Search results",
                                for (index, hit) in results.hits.iter().take(RESULT_LIMIT).enumerate() {
                                    li { key: "{index}-{hit.plan.id}-{hit.location()}-{hit.field.name()}", class: "planning-search-hit", "data-field": hit.field.name(),
                                        OpenPlanDetail { id: hit.plan.id.to_string(), class: "planning-search-open", title: "Open plan details",
                                            if hit.field == Field::Asset {
                                                match hit.thumbnail(&snapshot) {
                                                    | Some(src) => rsx! { span { class: "planning-search-thumbnail", img { src, alt: "Preview of {hit.path}", loading: "lazy" } } },
                                                    | None => rsx! { span { class: "planning-search-thumbnail planning-search-format", "data-format": file_format(&hit.path), "aria-hidden": "true", "{file_format(&hit.path).to_uppercase()}" } },
                                                }
                                            }
                                            span { class: "planning-search-body",
                                                span { class: "planning-search-head",
                                                    span { class: "planning-kind", "{hit.field.label()}" }
                                                    if hit.field == Field::Asset { span { class: "format-pill", "data-format": file_format(&hit.path), "{file_format(&hit.path).to_uppercase()}" } }
                                                    strong { class: "planning-search-plan", "{hit.plan.title()}" }
                                                    if let Some(phase) = hit.phase { span { class: "planning-search-phase", "{phase.id} — {phase.title}" } }
                                                }
                                                span { class: "planning-search-snippet",
                                                    "{hit.snippet.before}"
                                                    if !hit.snippet.matched.is_empty() { mark { "{hit.snippet.matched}" } }
                                                    "{hit.snippet.after}"
                                                }
                                                span { class: "planning-search-source small muted", code { "{hit.location()}" } " · {provenance(&snapshot, hit.plan)}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                | Err(Problem::TooLong) => rsx! { p { role: "alert", class: "source-feedback", "data-tone": "error", Icon { name: "alert" } "The query is longer than {QUERY_LIMIT} characters; shorten it to search." } },
                | Err(Problem::Regex(_)) => rsx! { p { class: "muted", "Fix the regular expression to search." } },
            }
        }
    }
}
/// Bounded context around the first occurrence `marker` finds, else the start of the text.
pub(crate) fn snippet(text: &str, marker: Option<&Regex>) -> Snippet {
    let trimmed = text.trim();
    let (start, end) = marker
        .and_then(|regex| regex.find(trimmed))
        .map_or((0, 0), |found| (found.start(), found.end()));
    let head = trimmed.get(..start).unwrap_or_default();
    let found = trimmed.get(start..end).unwrap_or_default();
    let tail = trimmed.get(end..).unwrap_or_default();
    let skipped = head.chars().count().saturating_sub(CONTEXT);
    let width = if found.is_empty() { CONTEXT.saturating_mul(2) } else { CONTEXT };
    let clip = |value: &str, limit: usize| {
        let kept = value.chars().take(limit).collect::<String>();
        if value.chars().nth(limit).is_some() {
            format!("{kept}…")
        } else {
            kept
        }
    };
    Snippet {
        after: clip(tail, width),
        before: format!("{}{}", if skipped > 0 { "…" } else { "" }, head.chars().skip(skipped).collect::<String>()),
        matched: clip(found, MATCH_WIDTH),
    }
}
/// Every searchable unit of one plan in result order.
/// Selection after flipping one file type, kept in `all` order; selecting every type returns `None`, which keeps every file.
pub(crate) fn toggled(current: Option<Vec<MimeType>>, kind: &MimeType, all: &[MimeType]) -> Option<Vec<MimeType>> {
    let selected = current.unwrap_or_else(|| all.to_vec());
    let included = !selected.contains(kind);
    let next: Vec<MimeType> = all
        .iter()
        .filter(|candidate| if *candidate == kind { included } else { selected.contains(candidate) })
        .cloned()
        .collect();
    (next.len() != all.len()).then_some(next)
}
fn units<'a>(plan: &'a Plan, corpus: &'a Corpus) -> Vec<Unit<'a>> {
    let entry: Rc<str> = Rc::from(format!("{}/{}", plan.root, plan.path));
    let assets = plan.assets.iter().map(|asset| {
        let path: Rc<str> = Rc::from(format!("{}/{}", plan.root, asset.path));
        Unit::new(plan, Field::Asset, &path, None, None, Cow::Owned(path.to_string()))
    });
    front(plan, &entry)
        .into_iter()
        .chain(markdown(plan, &entry))
        .chain(documents(plan, corpus))
        .chain(assets)
        .collect()
}
/// Bucket-relative paths of adjacent documents in queue order that have no readable text.
pub(crate) fn unsearched(portfolio: &Portfolio, corpus: &Corpus) -> Vec<String> {
    queue(portfolio)
        .into_iter()
        .flat_map(|row| {
            row.plan
                .documents
                .iter()
                .map(|document| format!("{}/{document}", row.plan.root))
                .filter(|path| corpus.text(row.plan, path).is_none())
                .collect::<Vec<_>>()
        })
        .collect()
}
