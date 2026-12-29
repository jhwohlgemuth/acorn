//! Numbers and category counts that dashboard tiles show, read from validated activities.
use super::TileId;
use acorn_schema::pid::{PersistentIdentifierParse, ORCID};
use acorn_schema::standard::rads::MetadataField;
use acorn_schema::validation::rules;
use acorn_schema::MediaObject;
use acorn_web::session::{self, SuppliedFile};
use alloc::collections::BTreeMap;
use core::cmp::Reverse;
use serde_json::Value;
use strum::EnumMessage;

mod license;

use license::{Terms, NOT_STATED};

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/// Longest span drawn by month, in months, before a trend is drawn by quarter.
const MOST_MONTHS: u32 = 36;
/// Longest span drawn by quarter, in months, before a trend is drawn by year.
const MOST_QUARTER_MONTHS: u32 = 120;
/// Label of the categories a chart adds up because it has no room for them.
pub(super) const OTHER: &str = "Other";
/// Validated activities with the files that hold them.
pub(super) type Records<'a> = [(&'a SuppliedFile, &'a Value)];
/// What a tile shows.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Content {
    /// Category counts drawn as a chart.
    Counts(Tally),
    /// How many activities fill in each field.
    Coverage(Coverage),
    /// A single number.
    Figure(Figure),
    /// Counts over time.
    Trend(Trend),
    /// The latest logbook entries.
    Updates(Vec<Update>),
}
/// Length of time that one point of a trend covers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Period {
    #[default]
    Month,
    Quarter,
    Year,
}
/// One category with the number of times it was counted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Category {
    pub(super) label: String,
    pub(super) count: usize,
}
/// Activities that have a value in each important field, in a fixed order.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Coverage {
    pub(super) fields: Vec<Category>,
    /// Activities counted.
    pub(super) total: usize,
}
/// A single number with a line of context when it has one.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Figure {
    pub(super) value: usize,
    pub(super) detail: Option<String>,
}
/// Category counts, largest first.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Tally {
    pub(super) categories: Vec<Category>,
    /// Shown instead of a chart when there is nothing to count.
    pub(super) empty: &'static str,
    /// What the reader has to know about how categories are counted.
    pub(super) note: Option<&'static str>,
    /// Everything that was counted, of which each category is a share.
    pub(super) total: usize,
    /// What the total of every category counts.
    pub(super) unit: &'static str,
}
/// Counts for every period from the first recorded date to the last, including periods with none.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Trend {
    pub(super) points: Vec<Category>,
    pub(super) period: Period,
    /// Shown instead of a chart when nothing has a date.
    pub(super) empty: &'static str,
    /// How many activities the trend leaves out, and why.
    pub(super) note: Option<String>,
}
/// A logbook entry that already happened.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Update {
    /// File that holds the activity.
    pub(super) path: String,
    pub(super) title: String,
    /// Calendar date as recorded, in the entry's own time zone.
    pub(super) date: String,
    pub(super) timestamp: String,
    pub(super) summary: String,
    /// Recorded project health, for entries that report one.
    pub(super) health: Option<String>,
}
impl Content {
    /// Whether these activities record nothing for the tile to show.
    pub(super) fn is_empty(&self) -> bool {
        match self {
            | Self::Counts(tally) => tally.categories.is_empty(),
            | Self::Coverage(coverage) => coverage.fields.iter().all(|field| field.count == 0),
            | Self::Figure(figure) => figure.value == 0,
            | Self::Trend(trend) => trend.points.is_empty(),
            | Self::Updates(updates) => updates.is_empty(),
        }
    }
    /// The content of a tile for these activities.
    pub(super) fn of(id: TileId, records: &Records<'_>) -> Self {
        match id {
            | TileId::Activities => Self::Figure(Figure::activities(records)),
            | TileId::ActivityStarts => Self::Trend(Trend::starts(records)),
            | TileId::Contributors => Self::Figure(Figure::contributors(records)),
            | TileId::Coverage => Self::Coverage(Coverage::of(records)),
            | TileId::Health => Self::Counts(Tally::health(records)),
            | TileId::Identifiers => Self::Counts(Tally::identifiers(records)),
            | TileId::LogbookEntries => Self::Trend(Trend::entries(records)),
            | TileId::OpenSource => Self::Counts(Tally::open_source(records)),
            | TileId::OrganizationActivities => Self::Counts(Tally::organizations(records)),
            | TileId::Organizations => Self::Figure(Figure::organizations(records)),
            | TileId::OutputYears => Self::Trend(Trend::outputs(records)),
            | TileId::Outputs => Self::Figure(Figure::outputs(records)),
            | TileId::Partners => Self::Counts(Tally::partners(records)),
            | TileId::RecentUpdates => Self::Updates(Update::latest(records)),
            | TileId::Statuses => Self::Counts(Tally::statuses(records)),
            | TileId::Technology => Self::Counts(Tally::technology(records)),
            | TileId::TopTopics => Self::Counts(Tally::topics(records)),
            | TileId::UniqueIdentifiers => Self::Figure(Figure::identifiers(records)),
        }
    }
}
impl Coverage {
    /// Count activities by the fields they fill in, whichever accepted name a field was written under.
    pub(super) fn of(records: &Records<'_>) -> Self {
        let field = |label: &str, present: &dyn Fn(&Value) -> bool| Category {
            label: label.to_owned(),
            count: records.iter().filter(|(_, activity)| present(activity)).count(),
        };
        let any = |names: &'static [&'static str]| move |activity: &Value| names.iter().any(|name| many(activity, name).into_iter().any(is_filled));
        let doi = |activity: &Value| {
            let own = session::own_identifiers(activity).into_iter();
            own.filter_map(|(_, identifier)| identifier).any(|identifier| identifier.kind.is_doi())
        };
        let orcid = |activity: &Value| {
            let contributors = many(activity, "contributors");
            contributors.iter().any(|person| !ORCID::find_all(person.to_string()).is_empty())
        };
        let image = |activity: &Value| ["media", "graphics"].into_iter().flat_map(|name| many(activity, name)).any(is_image);
        Self {
            fields: vec![
                field("DOI", &doi),
                field("Contributor ORCID", &orcid),
                field("Funder", &any(MetadataField::Funders.get_serializations())),
                field("Dates", &any(MetadataField::TypedDates.get_serializations())),
                field("Outputs", &any(&["outputs"])),
                field("Image", &image),
            ],
            total: records.len(),
        }
    }
    /// Rounded percentage of activities, which is 0 or 100 only when none or all of them have the field.
    pub(super) fn percent(&self, count: usize) -> usize {
        percent(count, self.total)
    }
}
impl Figure {
    /// Activities, with how many of them are active.
    pub(super) fn activities(records: &Records<'_>) -> Self {
        let active = records.iter().filter(|(_, value)| session::activity_status(value) == "active").count();
        Self {
            value: records.len(),
            detail: (active > 0).then(|| format!("{active} active")),
        }
    }
    /// Different people named as contributors.
    pub(super) fn contributors(records: &Records<'_>) -> Self {
        Self {
            value: session::entities(records, "contributors").len(),
            detail: None,
        }
    }
    /// Different persistent identifiers, with how many types they have.
    pub(super) fn identifiers(records: &Records<'_>) -> Self {
        let types = session::distribution(session::identifier_labels(records)).len();
        let noun = if types == 1 { "type" } else { "types" };
        Self {
            value: session::identifiers(records).len(),
            detail: (types > 0).then(|| format!("{types} {noun}")),
        }
    }
    /// Different organizations.
    pub(super) fn organizations(records: &Records<'_>) -> Self {
        Self {
            value: session::entities(records, "organizations").len(),
            detail: None,
        }
    }
    /// Publications, datasets, software and other outputs, with how many activities list one.
    pub(super) fn outputs(records: &Records<'_>) -> Self {
        let listed = records.iter().map(|(_, value)| many(value, "outputs").len()).collect::<Vec<_>>();
        let sources = listed.iter().filter(|count| **count > 0).count();
        let noun = if sources == 1 { "activity" } else { "activities" };
        Self {
            value: listed.iter().sum(),
            detail: (sources > 0).then(|| format!("{sources} {noun}")),
        }
    }
}
impl Period {
    /// Label of the period that holds this month, counted from the start of year zero.
    fn label(self, month: u32) -> String {
        let (year, month) = (month / 12, month % 12);
        let name = month_name(month);
        match self {
            | Self::Month => format!("{name} {year}"),
            | Self::Quarter => format!("Q{} {year}", (month / 3).saturating_add(1)),
            | Self::Year => year.to_string(),
        }
    }
    const fn months(self) -> u32 {
        match self {
            | Self::Month => 1,
            | Self::Quarter => 3,
            | Self::Year => 12,
        }
    }
    /// Table heading and the end of "by month".
    pub(super) const fn name(self) -> &'static str {
        match self {
            | Self::Month => "Month",
            | Self::Quarter => "Quarter",
            | Self::Year => "Year",
        }
    }
    /// The shortest period that keeps a span of this many months readable.
    const fn spanning(months: u32) -> Self {
        match months {
            | 0..=MOST_MONTHS => Self::Month,
            | 0..=MOST_QUARTER_MONTHS => Self::Quarter,
            | _ => Self::Year,
        }
    }
}
impl Tally {
    /// A number of what the tile counts, such as "1 activity".
    pub(super) fn counted(&self, count: usize) -> String {
        let unit = match self.unit {
            | "activities" if count == 1 => "activity",
            | "unique IDs" if count == 1 => "unique ID",
            | unit => unit,
        };
        format!("{count} {unit}")
    }
    /// The `limit` largest categories, with every other one added up as [`OTHER`].
    pub(super) fn grouped(&self, limit: usize) -> Vec<Category> {
        let (shown, _) = self.leading(limit);
        let rest = self.categories.iter().skip(limit).map(|category| category.count).sum::<usize>();
        let other = (rest > 0).then(|| Category {
            label: OTHER.to_owned(),
            count: rest,
        });
        shown.iter().cloned().chain(other).collect()
    }
    /// Project health from the latest status update of each activity that has one.
    pub(super) fn health(records: &Records<'_>) -> Self {
        let latest = records.iter().filter_map(|(_, activity)| {
            let updates = logbook(activity).into_iter().filter_map(|entry| {
                let status = entry.pointer("/health/status").and_then(Value::as_str);
                let time = entry["timestamp"].as_str().and_then(|time| rules::parse_timestamp(time).ok());
                time.zip(status)
            });
            updates.max_by_key(|(time, _)| *time).map(|(_, status)| sentence_case(status))
        });
        let categories = ranked(session::distribution(latest));
        Self {
            total: categories.iter().map(|category| category.count).sum(),
            categories,
            empty: "No status updates in these activities",
            note: Some("From the latest status update of each activity."),
            unit: "activities",
        }
    }
    /// How often each identifier type occurs among the different identifiers.
    pub(super) fn identifiers(records: &Records<'_>) -> Self {
        let categories = ranked(session::distribution(session::identifier_labels(records)));
        Self {
            total: categories.iter().map(|category| category.count).sum(),
            categories,
            empty: "No identifiers in these activities",
            note: Some("Unique values across these activities."),
            unit: "unique IDs",
        }
    }
    /// The first `limit` categories with the number left out.
    pub(super) fn leading(&self, limit: usize) -> (&[Category], usize) {
        let shown = self.categories.get(..limit).unwrap_or(&self.categories);
        (shown, self.categories.len().saturating_sub(shown.len()))
    }
    /// Activities whose recorded rights make them open source, closed source or neither, counting each once.
    pub(super) fn open_source(records: &Records<'_>) -> Self {
        let labels = records.iter().map(|(_, activity)| Terms::label(&many(activity, "rights")));
        let categories = ranked(session::distribution(labels));
        let stated = categories.iter().any(|category| category.label != NOT_STATED);
        Self {
            categories: if stated { categories } else { Vec::new() },
            empty: "No licenses in these activities",
            note: Some("From recorded rights. Open source means an OSI-approved license."),
            total: records.len(),
            unit: "activities",
        }
    }
    /// Activities that name each organization.
    pub(super) fn organizations(records: &Records<'_>) -> Self {
        let name = |organization: &Value| {
            let name = organization.as_str().or_else(|| organization["name"].as_str());
            name.map(str::to_owned)
        };
        Self {
            categories: per_activity(records, "organizations", name),
            empty: "No organizations in these activities",
            note: Some("Activities can name more than one organization."),
            total: records.len(),
            unit: "activities",
        }
    }
    /// Activities that name each partner.
    pub(super) fn partners(records: &Records<'_>) -> Self {
        Self {
            categories: per_activity(records, "partners", text),
            empty: "No partners in these activities",
            note: Some("Activities can name more than one partner."),
            total: records.len(),
            unit: "activities",
        }
    }
    /// Activities with each status.
    pub(super) fn statuses(records: &Records<'_>) -> Self {
        Self {
            categories: ranked(session::distribution(
                records.iter().map(|(_, value)| sentence_case(session::activity_status(value))),
            )),
            empty: "No activities",
            note: None,
            total: records.len(),
            unit: "activities",
        }
    }
    /// Activities that name each technology.
    pub(super) fn technology(records: &Records<'_>) -> Self {
        Self {
            categories: per_activity(records, "technology", text),
            empty: "No technology in these activities",
            note: Some("Activities can name more than one technology."),
            total: records.len(),
            unit: "activities",
        }
    }
    /// Activities with each keyword.
    pub(super) fn topics(records: &Records<'_>) -> Self {
        Self {
            categories: per_activity(records, "keywords", |value| session::topic(value).map(str::to_owned)),
            empty: "No keywords in these activities",
            note: Some("Activities can appear under more than one topic."),
            total: records.len(),
            unit: "activities",
        }
    }
}
impl Trend {
    /// Logbook entries that already happened, by the month they were recorded for.
    pub(super) fn entries(records: &Records<'_>) -> Self {
        let dates = records.iter().map(|(_, activity)| {
            let entries = logbook(activity).into_iter().filter(|entry| entry["state"] != "upcoming");
            entries.filter_map(|entry| month(&entry["timestamp"])).collect()
        });
        Self::new(dates.collect(), None, "No logbook entries in these activities", "no logbook entry")
    }
    /// Count dates given per activity as months, in periods of `period` or of a length that suits their span.
    fn new(dates: Vec<Vec<u32>>, period: Option<Period>, empty: &'static str, missing: &str) -> Self {
        let undated = dates.iter().filter(|dates| dates.is_empty()).count();
        let total = dates.len();
        let months = dates.into_iter().flatten().collect::<Vec<_>>();
        let first = months.iter().min().copied().unwrap_or_default();
        let last = months.iter().max().copied().unwrap_or_default();
        let period = period.unwrap_or(Period::spanning(last.saturating_sub(first).saturating_add(1)));
        let index = |month: u32| month.checked_div(period.months()).unwrap_or_default();
        let counts = months.iter().fold(BTreeMap::new(), |mut counts, month| {
            let count = counts.entry(index(*month)).or_insert(0_usize);
            *count = count.saturating_add(1);
            counts
        });
        let points = (index(first)..=index(last)).map(|index| Category {
            label: period.label(index.saturating_mul(period.months())),
            count: counts.get(&index).copied().unwrap_or_default(),
        });
        let verb = if undated == 1 { "has" } else { "have" };
        Self {
            points: if months.is_empty() { Vec::new() } else { points.collect() },
            period,
            empty,
            note: (undated > 0).then(|| format!("{undated} of {total} activities {verb} {missing}.")),
        }
    }
    /// Outputs by publication year.
    pub(super) fn outputs(records: &Records<'_>) -> Self {
        let dates = records.iter().map(|(_, activity)| {
            let years = many(activity, "outputs")
                .into_iter()
                .filter_map(|output| output["publicationYear"].as_u64());
            let years = years.filter_map(|year| u32::try_from(year).ok()).filter(|year| *year <= 9999);
            years.map(|year| year.saturating_mul(12)).collect()
        });
        Self::new(
            dates.collect(),
            Some(Period::Year),
            "No outputs with a publication year in these activities",
            "no output with a year",
        )
    }
    /// Activities by the first start date recorded for each.
    pub(super) fn starts(records: &Records<'_>) -> Self {
        let dates = records.iter().map(|(_, activity)| {
            let names = MetadataField::TypedDates.get_serializations().iter();
            let dates = names.flat_map(|name| many(activity, name));
            let starts = dates
                .filter(|date| date["dateType"] == "StartDate")
                .filter_map(|date| month(&date["date"]));
            starts.min().into_iter().collect()
        });
        Self::new(dates.collect(), None, "No start dates in these activities", "no start date")
    }
}
impl Update {
    /// Entries of every logbook, newest first, without those planned for later or missing a complete timestamp.
    pub(super) fn latest(records: &Records<'_>) -> Vec<Self> {
        let entries = records.iter().flat_map(|(file, activity)| {
            let entries = logbook(activity).into_iter().filter(|entry| entry["state"] != "upcoming");
            entries.filter_map(move |entry| {
                let time = entry["timestamp"].as_str().and_then(|time| rules::parse_timestamp(time).ok());
                time.zip(Self::new(file, activity, entry))
            })
        });
        let mut entries = entries.collect::<Vec<_>>();
        entries.sort_by_key(|(time, _)| Reverse(*time));
        entries.into_iter().map(|(_, update)| update).collect()
    }
    fn new(file: &SuppliedFile, activity: &Value, entry: &Value) -> Option<Self> {
        let timestamp = &entry["timestamp"];
        let day = timestamp
            .as_str()
            .and_then(|text| text.get(8..10))
            .and_then(|day| day.parse::<u32>().ok());
        month(timestamp).zip(day).map(|(month, day)| Self {
            path: file.path.clone(),
            title: text(&activity["title"]).unwrap_or_else(|| file.path.clone()),
            date: format!("{} {day}, {}", month_name(month % 12), month / 12),
            timestamp: text(timestamp).unwrap_or_default(),
            summary: text(&entry["summary"]).unwrap_or_default(),
            health: entry.pointer("/health/status").and_then(text),
        })
    }
}
/// Whether a value says anything: text that is not blank, a number, or a list or object that holds either.
fn is_filled(value: &Value) -> bool {
    match value {
        | Value::Array(values) => values.iter().any(is_filled),
        | Value::Null => false,
        | Value::Object(fields) => fields.values().any(is_filled),
        | Value::String(text) => !text.trim().is_empty(),
        | Value::Bool(_) | Value::Number(_) => true,
    }
}
/// Whether a media entry names an image file, leaving out videos and drawings that ACORN saved.
fn is_image(value: &Value) -> bool {
    match serde_json::from_value::<MediaObject>(value.clone()) {
        | Ok(MediaObject::Image(image)) if !image.is_saved_drawing() => image.content_url.is_some_and(|url| !url.trim().is_empty()),
        | Ok(_) | Err(_) => false,
    }
}
/// Entries of an activity's logbook, in the order recorded.
fn logbook(activity: &Value) -> Vec<&Value> {
    session::many(activity.pointer("/logbook/entries").unwrap_or(&Value::Null))
}
/// Every value of a metadata field, whether it holds one or many.
fn many<'a>(activity: &'a Value, field: &str) -> Vec<&'a Value> {
    let value = activity.get("meta").and_then(|meta| meta.get(field));
    session::many(value.unwrap_or(&Value::Null))
}
/// Month of a complete timestamp, counted from the start of year zero, as its own time zone names it.
///
/// An entry recorded late on the last day of a month stays in that month wherever it is read.
fn month(value: &Value) -> Option<u32> {
    let text = value.as_str().filter(|text| rules::parse_timestamp(text).is_ok());
    let part = |range: core::ops::Range<usize>| text.and_then(|text| text.get(range)).and_then(|part| part.parse::<u32>().ok());
    part(0..4)
        .zip(part(5..7))
        .map(|(year, month)| year.saturating_mul(12).saturating_add(month.saturating_sub(1)))
}
/// Short name of a month counted from zero.
fn month_name(month: u32) -> &'static str {
    let index = usize::try_from(month).ok();
    index.and_then(|index| MONTHS.get(index)).copied().unwrap_or_default()
}
/// Activities per value of a metadata field, counting an activity once for each and ignoring letter case.
fn per_activity(records: &Records<'_>, field: &str, label: impl Fn(&Value) -> Option<String>) -> Vec<Category> {
    let counts = records.iter().fold(BTreeMap::<String, Category>::new(), |mut counts, (_, activity)| {
        let labels = many(activity, field)
            .into_iter()
            .filter_map(&label)
            .map(|label| label.trim().to_owned())
            .filter(|label| !label.is_empty())
            .map(|label| (label.to_lowercase(), label));
        // Collected backwards, so the first spelling in the activity is kept.
        for (key, label) in labels.rev().collect::<BTreeMap<_, _>>() {
            let category = counts.entry(key).or_insert(Category { label, count: 0 });
            category.count = category.count.saturating_add(1);
        }
        counts
    });
    ranked(counts.into_values().map(|Category { label, count }| (label, count)))
}
/// Rounded percentage of `total`, which is 0 or 100 only when `count` is none or all of it.
pub(super) fn percent(count: usize, total: usize) -> usize {
    let whole = total.max(1);
    let halves = count.saturating_mul(200).saturating_add(whole);
    let rounded = halves.checked_div(whole.saturating_mul(2)).unwrap_or_default();
    match count {
        | 0 => 0,
        | count if count >= total => 100,
        | _ => rounded.clamp(1, 99),
    }
}
/// Categories from the largest count to the smallest, then by label.
fn ranked(counts: impl IntoIterator<Item = (String, usize)>) -> Vec<Category> {
    let mut categories = counts.into_iter().map(|(label, count)| Category { label, count }).collect::<Vec<_>>();
    categories.sort_by_cached_key(|category| (Reverse(category.count), category.label.to_lowercase(), category.label.clone()));
    categories
}
/// A stored name such as `on-track` as people read it: "On track".
pub(super) fn sentence_case(name: &str) -> String {
    let words = name.replace('-', " ");
    let mut letters = words.chars();
    letters
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}
fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

#[cfg(test)]
mod tests;
