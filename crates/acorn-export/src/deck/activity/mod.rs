//! Research activities as deck content.
use super::diagram::{Owner, Sources};
use super::markdown::{parse, prose as typeset};
use super::{
    omitted, warning, Amount, Block, Chart, ChartKind, Content, DeckError, Detail, Fact, Group, Href, Image, ImageData, Item, Key, Part, Profile,
    ProjectionOptions, Reference, Run, Section, SourceKind, Style,
};
use crate::util::constants::{MAX_SOURCES, MAX_UPDATES, MIN_CHARTED_PROJECTS, PORTFOLIO_TITLE};
use acorn_core::prelude::alloc::{format, vec, String, ToString, Vec};
use acorn_core::util::StringExt;
use acorn_core::Diagnostic;
use acorn_macros::With;
use acorn_schema::namespaces::DEFAULT_DOI_SCHEMA_URI;
use acorn_schema::standard::rads::aspect::{AspectAttribute, AspectFramework, AspectLevel, Data, Maturity};
use acorn_schema::standard::rads::logbook::{ActivityEntry, LogbookEntry};
use acorn_schema::standard::rads::{ResearchActivity, Sections};
use acorn_schema::{ClassificationLevel, MediaObject, Notes, Other};
use strum::IntoEnumIterator;

/// One research activity and what the host already loaded for it.
#[derive(Clone, Debug, With)]
pub struct ActivitySource<'a> {
    /// The activity.
    #[with(skip)]
    pub activity: &'a ResearchActivity,
    /// Its lead image, or why the host could not load it; none when the host did not look.
    #[with(some)]
    pub image: Option<ImageData>,
    /// Path of its record, relative to the bucket.
    #[with(skip)]
    pub path: String,
}
impl<'a> ActivitySource<'a> {
    /// An activity whose image was not loaded.
    pub fn new(activity: &'a ResearchActivity, path: impl Into<String>) -> Self {
        Self {
            activity,
            image: None,
            path: path.into(),
        }
    }
    /// Levels in words with their place on the scale, then the data the technology uses.
    fn aspect(&self) -> Vec<Part> {
        let levels = self
            .levels()
            .into_iter()
            .map(|level| Fact::new(level.attribute.to_string(), level.to_string()));
        let data = self
            .data()
            .into_iter()
            .map(|(origin, details)| Fact::new(format!("{origin} data"), details));
        facts_part(levels.chain(data).collect())
    }
    fn aspect_chart(&self) -> Vec<Part> {
        let chart = self.rose().map(|chart| Part::Block(Block::Chart(chart)));
        chart.into_iter().collect()
    }
    fn contact(&self) -> Vec<Part> {
        let contact = &self.activity.contact;
        let link = |href: String, text: &str| {
            let run = Run {
                href: Href::parse(&href),
                style: Style::Plain,
                text: text.to_string(),
            };
            Some(run).filter(|run| !run.text.is_empty()).into_iter().collect::<Vec<_>>()
        };
        let facts = vec![
            Fact::new("Name", self.lead()),
            Fact::new("Role", contact.job_title.clone()),
            Fact::new("Organization", contact.organization.clone()),
            Fact {
                label: "Email".to_string(),
                value: link(format!("mailto:{}", contact.email), &contact.email),
            },
            Fact::new("Phone", contact.telephone.clone()),
            Fact {
                label: "Profile".to_string(),
                value: link(contact.url.clone(), &contact.url),
            },
        ];
        facts_part(facts)
    }
    fn credits(&self) -> Vec<Part> {
        let meta = &self.activity.meta;
        let notes = self.formatted_notes();
        let list = |values: Option<&Vec<String>>| values.map(|values| values.join(" and ")).unwrap_or_default();
        let resolver = format!("{DEFAULT_DOI_SCHEMA_URI}/");
        let citations = meta.doi.iter().flat_map(|values| values.iter()).map(|doi| Run {
            href: Href::parse(&format!("{resolver}{}", doi.trim_start_matches(&resolver))),
            style: Style::Plain,
            text: doi.clone(),
        });
        let separated = citations.enumerate().flat_map(|(index, run)| {
            let separator = (index > 0).then(|| Run {
                text: ", ".to_string(),
                ..Run::default()
            });
            separator.into_iter().chain([run])
        });
        let facts = vec![
            Fact::new("PI(s)/Facility Lead(s)", self.lead()),
            Fact::new("Collaborating Institution(s)", self.partners().join(", ")),
            Fact::new("Program", list(notes.and_then(|notes| notes.programs.as_ref()))),
            Fact::new("Program Manager", list(notes.and_then(|notes| notes.managers.as_ref()))),
            Fact {
                label: "Publication(s) for this work".to_string(),
                value: separated.collect(),
            },
        ];
        facts_part(facts)
    }
    /// Origin of each data set that ASPECT describes, with what is known of it.
    fn data(&self) -> Vec<(&'static str, String)> {
        let sets = self.activity.aspect.iter().flat_map(|aspect| aspect.data.iter().flatten());
        sets.filter_map(Data::summary).collect()
    }
    fn formatted_notes(&self) -> Option<&Notes> {
        match self.activity.notes.as_ref() {
            | Some(Other::Formatted(notes)) => Some(notes),
            | _ => None,
        }
    }
    fn funders(&self) -> Vec<String> {
        let funders = self.activity.meta.funders.iter().flat_map(|values| values.iter());
        unique(funders.map(|funding| funding.name.clone()))
    }
    fn group(&self, options: &ProjectionOptions) -> (Group<Part>, Vec<Diagnostic>) {
        let activity = self.activity;
        let sections = activity.sections.as_ref();
        let owner = Owner::Project(self.path.clone());
        let named = sections.map(prose).unwrap_or_default();
        let sources = Sources::new(
            named
                .iter()
                .flat_map(|(_, heading, texts)| texts.iter().map(move |text| (*heading, text.as_str()))),
            &owner,
        );
        let written = named.iter().filter_map(|(key, heading, texts)| {
            let parts = if texts.len() == 1 && !is_list(*key) {
                text(&texts.join(""), &sources)
            } else {
                list(texts, &sources)
            };
            Section::new(*key, *heading, parts)
        });
        let research = sections.and_then(|sections| {
            let focus = Run::plain(sections.research.focus.clone());
            let focus = (!focus.is_empty()).then_some(Part::Block(Block::Paragraph(focus)));
            let parts = focus.into_iter().chain(list(&sections.research.areas, &sources)).collect();
            Section::new(Key::Research, "Research focus", parts)
        });
        let summary = sections.and_then(|sections| {
            let parts = text(&sections.mission, &sources)
                .into_iter()
                .chain(list(&sections.impact, &sources))
                .collect();
            Section::new(Key::Summary, "Summary", parts)
        });
        let comments = named.iter().filter_map(|(_, heading, texts)| {
            let fenced = texts.iter().filter(|text| text.contains("```"));
            let count: usize = fenced.map(|text| parse(text, &sources).comments).sum();
            (count > 0).then(|| omitted(&self.path, *heading, format!("{count} HTML comments are not shown")))
        });
        let comments: Vec<Diagnostic> = comments.collect();
        let (image, image_report) = self.lead_image();
        let (updates, updates_report) = self.updates(options.updates);
        let all = Section::new(Key::Identity, "Overview", self.identity())
            .into_iter()
            .chain(Section::new(
                Key::Image,
                "Image",
                image.into_iter().map(|image| Part::Block(Block::Image(image))).collect(),
            ))
            .chain(written)
            .chain(research)
            .chain(Section::new(Key::Aspect, "ASPECT", self.aspect()))
            .chain(Section::new(Key::AspectChart, "ASPECT profile", self.aspect_chart()))
            .chain(Section::new(Key::Organizations, "Partners and funders", self.organizations()))
            .chain(Section::new(Key::Updates, "Recent updates", updates))
            .chain(Section::new(Key::Contact, "Contact", self.contact()))
            .chain(Section::new(Key::Credits, "Credits", self.credits()))
            .chain(Section::new(Key::References, "References", references([self])))
            .chain(summary)
            .collect();
        let group = Group {
            cites: Reference::collect([activity]).iter().map(Reference::key).collect(),
            notes: self.speaker_notes(),
            origin: self.path.clone(),
            sections: all,
            subtitle: activity.subtitle.clone().filter(|subtitle| !subtitle.is_empty()),
            title: activity.title.clone(),
        };
        let report = image_report.into_iter().chain(updates_report).chain(comments).chain(self.omissions());
        (group, report.collect())
    }
    fn identity(&self) -> Vec<Part> {
        let status = self.activity.meta.status.to_string();
        facts_part(vec![
            Fact::new("Status", status.capitalized()),
            Fact::new("Lead", self.lead()),
            Fact::new("Organization", self.activity.contact.organization.clone()),
        ])
    }
    fn labels(&self) -> (Option<String>, ClassificationLevel) {
        let meta = &self.activity.meta;
        (meta.draft.then(|| "DRAFT".to_string()), meta.classification.clone().unwrap_or_default())
    }
    fn lead(&self) -> String {
        let contact = &self.activity.contact;
        format!("{} {}", contact.given_name, contact.family_name).trim().to_string()
    }
    /// The first authored image, with a labelled placeholder when its data is missing.
    fn lead_image(&self) -> (Option<Image>, Vec<Diagnostic>) {
        // A saved diagram already shows where its source is.
        let drawing = |media: &&MediaObject| matches!(media, MediaObject::Image(image) if image.is_saved_drawing());
        let all = self.activity.meta.media.iter().flat_map(|values| values.iter());
        let media = || all.clone().filter(|media| !drawing(media));
        let images: Vec<(&str, &str)> = media()
            .filter_map(|media| match media {
                | MediaObject::Image(image) => image.content_url.as_deref().map(|url| (url.trim(), image.caption.as_str())),
                | MediaObject::Video(_) => None,
            })
            .filter(|(url, _)| !url.is_empty())
            .collect();
        let extra = media().count().saturating_sub(1);
        let count = match extra {
            | 1 => "1 more image or video is not shown".to_string(),
            | _ => format!("{extra} more images or videos are not shown"),
        };
        let more = (extra > 0).then(|| omitted(&self.path, "meta.media", count));
        match images.first() {
            | Some((url, caption)) => {
                let data = self.image.clone().unwrap_or_else(|| ImageData::Missing("it was not loaded".to_string()));
                let missing = match &data {
                    | ImageData::Missing(reason) => {
                        let message = format!("The image {url} is not shown: {reason}");
                        Some(warning(&self.path, "image-missing", *url, message))
                    }
                    | _ => None,
                };
                let image = Image {
                    alt: Some(*caption)
                        .filter(|caption| !caption.is_empty())
                        .unwrap_or(&self.activity.title)
                        .to_string(),
                    caption: Some(caption.to_string()).filter(|caption| !caption.is_empty()),
                    data,
                };
                (Some(image), missing.into_iter().chain(more).collect())
            }
            | None => (None, more.into_iter().collect()),
        }
    }
    fn levels(&self) -> Vec<AspectLevel> {
        self.activity.aspect.as_ref().map(AspectFramework::levels).unwrap_or_default()
    }
    fn omissions(&self) -> Vec<Diagnostic> {
        let meta = &self.activity.meta;
        let aspect = self.activity.aspect.as_ref();
        let sets = aspect.and_then(|aspect| aspect.data.as_ref()).map_or(0, Vec::len);
        let fields = [
            ("aspect.computation", aspect.is_some_and(|aspect| aspect.computation.is_some())),
            ("aspect.data", sets > self.data().len()),
            ("meta.contributors", meta.contributors.is_some()),
            ("meta.infrastructure", meta.infrastructure.is_some()),
            ("meta.keywords", !meta.keywords.is_empty()),
            ("meta.raid", meta.raid.is_some()),
            ("meta.relatedResources", meta.related_resources.is_some()),
            ("meta.resources", meta.resources.is_some()),
            ("meta.ror", meta.ror.is_some()),
            ("meta.technology", !meta.technology.is_empty()),
            ("meta.typedDates", meta.typed_dates.is_some()),
            ("meta.websites", meta.websites.is_some()),
        ];
        let present = fields.into_iter().filter(|(_, present)| *present);
        let unread = Reference::unread(self.activity).into_iter().map(|(field, count)| {
            let message = match count {
                | 1 => "1 is not a reference, because ACORN cannot read an identifier in it".to_string(),
                | _ => format!("{count} are not references, because ACORN cannot read an identifier in them"),
            };
            omitted(&self.path, field, message)
        });
        present
            .map(|(field, _)| omitted(&self.path, field, "Not shown in presentations"))
            .chain(unread)
            .collect()
    }
    /// ASPECT levels as a rose, when any are stated.
    fn rose(&self) -> Option<Chart> {
        let levels = self
            .levels()
            .into_iter()
            .map(|level| Amount::average(level.attribute.to_string(), &[level.score]));
        Chart::rose("ASPECT profile", levels)
    }
    fn organizations(&self) -> Vec<Part> {
        let notes = self.formatted_notes();
        let joined = |values: Option<&Vec<String>>| values.map(|values| values.join(", ")).unwrap_or_default();
        facts_part(vec![
            Fact::new("Partners", self.partners().join(", ")),
            Fact::new("Funders", self.funders().join(", ")),
            Fact::new("Programs", joined(notes.and_then(|notes| notes.programs.as_ref()))),
            Fact::new("Program managers", joined(notes.and_then(|notes| notes.managers.as_ref()))),
        ])
    }
    fn partners(&self) -> Vec<String> {
        let meta = &self.activity.meta;
        let structured = meta
            .organizations
            .iter()
            .flat_map(|values| values.iter())
            .map(|organization| organization.name.clone());
        let named = meta.partners.iter().flat_map(|values| values.iter()).cloned();
        unique(named.chain(structured))
    }
    fn problem(&self) -> Option<DeckError> {
        let activity = self.activity;
        let unnamed = activity.title.trim().is_empty();
        let empty = !activity.meta.draft && activity.sections.is_none();
        match (unnamed, empty) {
            | (true, _) => Some(DeckError::Source(format!("{} has no title", self.path))),
            | (false, true) => {
                let message = format!("{} has no sections; only a draft may leave them out", self.path);
                Some(DeckError::Source(message))
            }
            | (false, false) => None,
        }
    }
    fn speaker_notes(&self) -> Vec<String> {
        let text = match self.activity.notes.as_ref() {
            | Some(Other::Formatted(notes)) => notes.presentation.clone(),
            | Some(Other::Unformatted(notes)) => Some(notes.clone()),
            | None => None,
        };
        text.filter(|text| !text.trim().is_empty()).into_iter().collect()
    }
    fn updates(&self, detail: Detail) -> (Vec<Part>, Vec<Diagnostic>) {
        let total = self.activity.logbook.as_ref().map_or(0, |logbook| logbook.entries.len());
        let mut entries: Vec<&ActivityEntry> = self
            .activity
            .logbook
            .iter()
            .flat_map(|logbook| &logbook.entries)
            .filter_map(|entry| match entry {
                | LogbookEntry::Activity(entry) if !entry.archived && detail == Detail::Include => Some(entry),
                | _ => None,
            })
            .collect();
        entries.sort_by(|left, right| right.timestamp.cmp(&left.timestamp));
        let shown = entries.len().min(MAX_UPDATES);
        let items: Vec<Item> = entries
            .into_iter()
            .take(MAX_UPDATES)
            .map(|entry| {
                let day = entry.timestamp.split('T').next().unwrap_or_default();
                Item::bullet(format!("{day}: {}", entry.summary))
            })
            .collect();
        let left = total.saturating_sub(shown);
        let report = (left > 0).then(|| omitted(&self.path, "logbook", format!("{left} logbook entries are not shown")));
        let parts = (!items.is_empty()).then_some(Part::Block(Block::List(items)));
        (parts.into_iter().collect(), report.into_iter().collect())
    }
}
impl Content<Part> {
    /// Project one or several research activities.
    ///
    /// # Errors
    ///
    /// Returns [`DeckError::Source`] when nothing or too much is selected, or an activity has no title or sections.
    pub fn activities(sources: &[ActivitySource<'_>], options: &ProjectionOptions) -> Result<Self, DeckError> {
        let problem = sources.iter().find_map(ActivitySource::problem);
        let projected = || sources.iter().map(|source| source.group(options)).unzip::<_, _, Vec<_>, Vec<_>>();
        match (sources, problem) {
            | ([], _) => Err(DeckError::Source("Select at least one project".to_string())),
            | _ if sources.len() > MAX_SOURCES => Err(DeckError::Source(format!("A presentation can combine up to {MAX_SOURCES} projects"))),
            | (_, Some(problem)) => Err(problem),
            | ([source], None) => {
                let (overview, report) = source.group(options);
                Ok(Self {
                    kind: SourceKind::Project,
                    labels: labels(sources),
                    members: Vec::new(),
                    overview,
                    report,
                })
            }
            | (_, None) => {
                let (members, reports) = projected();
                let overview = collection(sources);
                // A chart counts the keywords of several projects; a slide template that leaves it out reports that itself.
                let charted = overview.section(Key::KeywordsChart).is_some();
                let shown = |entry: &Diagnostic| charted && entry.path.as_deref() == Some("meta.keywords");
                Ok(Self {
                    kind: SourceKind::Projects,
                    labels: labels(sources),
                    overview,
                    members,
                    report: reports.into_iter().flatten().filter(|entry| !shown(entry)).collect(),
                })
            }
        }
    }
    /// Replace the deck title, for a named collection.
    pub fn with_title(self, title: impl Into<String>) -> Self {
        let overview = Group {
            title: title.into(),
            ..self.overview
        };
        Self { overview, ..self }
    }
}
/// Average level of each ASPECT attribute, when at least two projects state levels.
fn aspect_average(sources: &[ActivitySource<'_>]) -> Option<Chart> {
    let levels = aspect_levels(sources);
    let several = levels.iter().any(|(_, levels)| levels.len() > 1);
    let amounts = levels.iter().map(|(attribute, levels)| {
        let scores: Vec<u8> = levels.iter().map(|level| level.score).collect();
        Amount::average(attribute.to_string(), &scores)
    });
    several.then(|| Chart::rose("Average ASPECT profile", amounts)).flatten()
}
/// Levels of several projects by attribute, the lowest first.
fn aspect_levels(sources: &[ActivitySource<'_>]) -> Vec<(AspectAttribute, Vec<AspectLevel>)> {
    let all: Vec<AspectLevel> = sources.iter().flat_map(ActivitySource::levels).collect();
    let found = AspectAttribute::iter().map(|attribute| {
        let mut levels: Vec<AspectLevel> = all.iter().filter(|level| level.attribute == attribute).cloned().collect();
        levels.sort_by_key(|level| level.score);
        (attribute, levels)
    });
    found.filter(|(_, levels)| !levels.is_empty()).collect()
}
/// What several projects have in common in their ASPECT metadata.
fn aspect_summary(sources: &[ActivitySource<'_>]) -> Vec<Part> {
    let stated = sources.iter().filter(|source| !source.levels().is_empty()).count();
    let levels = aspect_levels(sources).into_iter().map(|(attribute, levels)| {
        let scores: Vec<u8> = levels.iter().map(|level| level.score).collect();
        let average = Amount::average(attribute.to_string(), &scores).text();
        let range = match (levels.first(), levels.last()) {
            | (Some(low), Some(high)) if low.score < high.score => format!("{} to {}", low.name, high.name),
            | (Some(only), _) => only.name.clone(),
            | (None, _) => String::new(),
        };
        Fact::new(attribute.to_string(), format!("{average} on average, {range}"))
    });
    let origins = ["Real", "Synthetic"].into_iter().filter_map(|origin| {
        let uses = |source: &&ActivitySource<'_>| source.data().iter().any(|(found, _)| *found == origin);
        let count = sources.iter().filter(uses).count();
        (count > 0).then(|| format!("{} in {count}", origin.to_lowercase()))
    });
    let data = origins.collect::<Vec<_>>().join(", ").capitalized();
    let counted = Fact::new("Projects", format!("{stated} of {} state levels", sources.len()));
    match stated > 1 {
        | true => facts_part([counted].into_iter().chain(levels).chain([Fact::new("Data", data)]).collect()),
        | false => Vec::new(),
    }
}
/// ASPECT levels of each project that states any.
fn aspect_table(sources: &[ActivitySource<'_>]) -> Vec<Part> {
    let short = |source: &ActivitySource<'_>| source.activity.title.split(": ").next().unwrap_or_default().to_string();
    let named = |source: &ActivitySource<'_>| {
        let name = short(source);
        let shared = sources.iter().filter(|other| short(other) == name).count() > 1;
        if shared {
            source.activity.title.clone()
        } else {
            name
        }
    };
    let rows = sources.iter().filter_map(|source| {
        let levels = source.levels();
        let cells = AspectAttribute::iter().map(|attribute| {
            let level = levels.iter().find(|level| level.attribute == attribute);
            level.map_or_else(|| "Not stated".to_string(), |level| format!("{} {}", level.score, level.name))
        });
        let cells = [named(source)].into_iter().chain(cells).map(Run::plain).collect();
        source.rose().map(|chart| Profile { cells, chart })
    });
    let rows: Vec<Profile> = rows.collect();
    let attributes = AspectAttribute::iter().map(|attribute| attribute.to_string());
    let header = ["Profile", "Project"]
        .map(String::from)
        .into_iter()
        .chain(attributes)
        .map(Run::plain)
        .collect();
    (rows.len() > 1)
        .then_some(Part::Block(Block::Profiles { header, rows }))
        .into_iter()
        .collect()
}
/// Title, contents and contacts shared by several projects.
fn collection(sources: &[ActivitySource<'_>]) -> Group<Part> {
    let titles = sources.iter().map(|source| Item::bullet(source.activity.title.clone())).collect();
    let rows = sources.iter().map(|source| {
        let email = Run {
            href: Href::parse(&format!("mailto:{}", source.activity.contact.email)),
            style: Style::Plain,
            text: source.activity.contact.email.clone(),
        };
        vec![Run::plain(source.activity.title.clone()), Run::plain(source.lead()), vec![email]]
    });
    let contacts = Block::Table {
        header: ["Project", "Contact", "Email"].map(Run::plain).to_vec(),
        rows: rows.collect(),
    };
    let sections = [
        Section::new(
            Key::Identity,
            "Overview",
            facts_part(vec![Fact::new("Projects", sources.len().to_string())]),
        ),
        Section::new(Key::Contents, "Contents", vec![Part::Block(Block::List(titles))]),
        Section::new(Key::Contact, "Contacts", vec![Part::Block(contacts)]),
        Section::new(Key::References, "References", references(sources)),
    ];
    let aspect = [
        Section::new(Key::AspectSummary, "ASPECT levels", aspect_summary(sources)),
        Section::new(Key::AspectProjects, "ASPECT by project", aspect_table(sources)),
    ];
    let charts = statistics(sources)
        .into_iter()
        .chain(aspect_average(sources).map(|chart| (Key::AspectChart, chart)));
    let charts = charts.filter_map(|(key, chart)| Section::new(key, chart.label.clone(), vec![Part::Block(Block::Chart(chart))]));
    Group {
        cites: Vec::new(),
        notes: Vec::new(),
        origin: sources.iter().map(|source| source.path.as_str()).collect::<Vec<_>>().join(", "),
        sections: sections.into_iter().chain(aspect).flatten().chain(charts).collect(),
        subtitle: None,
        title: PORTFOLIO_TITLE.to_string(),
    }
}
pub(super) fn facts_part(facts: Vec<Fact>) -> Vec<Part> {
    let present: Vec<Fact> = facts.into_iter().filter(|fact| !fact.value.is_empty()).collect();
    (!present.is_empty()).then_some(Part::Block(Block::Facts(present))).into_iter().collect()
}
const fn is_list(key: Key) -> bool {
    matches!(key, Key::Achievements | Key::Approach | Key::Capabilities | Key::Impact)
}
/// Draft and highest classification labels across the selection.
fn labels(sources: &[ActivitySource<'_>]) -> Vec<String> {
    let found: Vec<(Option<String>, ClassificationLevel)> = sources.iter().map(ActivitySource::labels).collect();
    let classification = found
        .iter()
        .map(|(_, level)| level)
        .max()
        .filter(|level| **level > ClassificationLevel::Unclassified);
    let draft = found.iter().find_map(|(draft, _)| draft.clone());
    classification.map(ToString::to_string).into_iter().chain(draft).collect()
}
/// Statements as bullets; one that holds a fenced block is parsed as Markdown instead.
fn list(texts: &[String], sources: &Sources) -> Vec<Part> {
    let bullet = |statement: &str| Item {
        text: typeset(statement),
        ..Item::default()
    };
    texts
        .iter()
        .filter(|text| !text.trim().is_empty())
        .fold(Vec::new(), |mut parts, statement| {
            match (statement.contains("```"), parts.last_mut()) {
                | (true, _) => parts.extend(text(statement, sources)),
                | (false, Some(Part::Block(Block::List(items)))) => items.push(bullet(statement)),
                | (false, _) => parts.push(Part::Block(Block::List(vec![bullet(statement)]))),
            }
            parts
        })
}
/// Prose sections with their slide headings.
fn prose(sections: &Sections) -> Vec<(Key, &'static str, Vec<String>)> {
    vec![
        (Key::Mission, "Mission", vec![sections.mission.clone()]),
        (Key::Challenge, "Challenge", vec![sections.challenge.clone()]),
        (Key::Approach, "Approach", sections.approach.clone()),
        (Key::Impact, "Impact", sections.impact.clone()),
        (Key::Achievements, "Achievements", sections.achievement.clone().unwrap_or_default()),
        (Key::Capabilities, "Capabilities", sections.capabilities.clone().unwrap_or_default()),
    ]
}
/// Works that the projects name.
fn references<'a, 'b: 'a>(sources: impl IntoIterator<Item = &'a ActivitySource<'b>>) -> Vec<Part> {
    let found = Reference::collect(sources.into_iter().map(|source| source.activity));
    (!found.is_empty()).then_some(Part::Block(Block::References(found))).into_iter().collect()
}
/// What several projects have in common, in charts.
fn statistics(sources: &[ActivitySource<'_>]) -> Vec<(Key, Chart)> {
    // A list of contents already says all there is to count in two projects.
    let sources = if sources.len() < MIN_CHARTED_PROJECTS { &[] } else { sources };
    let activities = || sources.iter().map(|source| source.activity);
    let statuses = activities().map(|activity| activity.meta.status.to_string().capitalized());
    let keywords = activities().flat_map(|activity| unique(activity.meta.keywords.iter().map(|keyword| keyword.replace('-', " ").capitalized())));
    let levels: Vec<Maturity> = activities()
        .filter_map(|activity| activity.aspect.as_ref().and_then(|aspect| aspect.maturity.clone()))
        .map(Maturity::from)
        .collect();
    let steps = [
        Maturity::Discovery,
        Maturity::Concept,
        Maturity::Development,
        Maturity::Prototype,
        Maturity::Proven,
    ];
    let maturity = steps.into_iter().map(|step| {
        let count = levels.iter().filter(|level| **level == step).count();
        Amount::count(step.to_string(), count)
    });
    let charts = [
        (Key::StatusChart, Chart::tally("Projects by status", statuses)),
        (Key::MaturityChart, Chart::new(ChartKind::Column, "Projects by maturity", maturity)),
        (Key::KeywordsChart, Chart::tally("Most common keywords", keywords)),
        (
            Key::FundersChart,
            Chart::tally("Projects by funder", sources.iter().flat_map(ActivitySource::funders)),
        ),
    ];
    charts.into_iter().filter_map(|(key, chart)| chart.map(|chart| (key, chart))).collect()
}
/// Plain prose; only fenced blocks are read as Markdown, so punctuation other than formulas stays as written.
fn text(value: &str, sources: &Sources) -> Vec<Part> {
    match value.contains("```") {
        | true => parse(value, sources).parts,
        | false => {
            let runs = Some(typeset(value)).filter(|runs| !runs.is_empty());
            runs.into_iter().map(|runs| Part::Block(Block::Paragraph(runs))).collect()
        }
    }
}
/// Names in order, each once.
fn unique(names: impl Iterator<Item = String>) -> Vec<String> {
    names.fold(Vec::new(), |found, name| {
        let known = found.contains(&name);
        found.into_iter().chain((!known).then_some(name)).collect()
    })
}

#[cfg(test)]
mod tests;
