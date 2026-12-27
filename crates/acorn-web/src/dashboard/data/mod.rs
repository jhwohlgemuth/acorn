//! Numbers and category counts that dashboard tiles show, read from validated activities.
use super::TileId;
use acorn_schema::validation::rules;
use acorn_web::session::{self, SuppliedFile};
use alloc::collections::BTreeMap;
use core::cmp::Reverse;
use serde_json::Value;

/// Label of the categories a chart adds up because it has no room for them.
pub(super) const OTHER: &str = "Other";
/// Validated activities with the files that hold them.
pub(super) type Records<'a> = [(&'a SuppliedFile, &'a Value)];
/// What a tile shows.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Content {
    /// Category counts drawn as a chart.
    Counts(Tally),
    /// A single number.
    Figure(Figure),
}
/// One category with the number of times it was counted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Category {
    pub(super) label: String,
    pub(super) count: usize,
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
    /// What the total of every category counts.
    pub(super) unit: &'static str,
}
impl Content {
    /// The content of a tile for these activities.
    pub(super) fn of(id: TileId, records: &Records<'_>) -> Self {
        match id {
            | TileId::Activities => Self::Figure(Figure::activities(records)),
            | TileId::Contributors => Self::Figure(Figure::contributors(records)),
            | TileId::Health => Self::Counts(Tally::health(records)),
            | TileId::Identifiers => Self::Counts(Tally::identifiers(records)),
            | TileId::OrganizationActivities => Self::Counts(Tally::organizations(records)),
            | TileId::Organizations => Self::Figure(Figure::organizations(records)),
            | TileId::Outputs => Self::Figure(Figure::outputs(records)),
            | TileId::Partners => Self::Counts(Tally::partners(records)),
            | TileId::Statuses => Self::Counts(Tally::statuses(records)),
            | TileId::Technology => Self::Counts(Tally::technology(records)),
            | TileId::TopTopics => Self::Counts(Tally::topics(records)),
            | TileId::UniqueIdentifiers => Self::Figure(Figure::identifiers(records)),
        }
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
impl Tally {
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
        Self {
            categories: ranked(session::distribution(latest)),
            empty: "No status updates in these activities",
            note: Some("From the latest status update of each activity."),
            unit: "activities",
        }
    }
    /// How often each identifier type occurs among the different identifiers.
    pub(super) fn identifiers(records: &Records<'_>) -> Self {
        Self {
            categories: ranked(session::distribution(session::identifier_labels(records))),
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
            unit: "activities",
        }
    }
    /// Activities that name each partner.
    pub(super) fn partners(records: &Records<'_>) -> Self {
        Self {
            categories: per_activity(records, "partners", text),
            empty: "No partners in these activities",
            note: Some("Activities can name more than one partner."),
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
            unit: "activities",
        }
    }
    /// Activities that name each technology.
    pub(super) fn technology(records: &Records<'_>) -> Self {
        Self {
            categories: per_activity(records, "technology", text),
            empty: "No technology in these activities",
            note: Some("Activities can name more than one technology."),
            unit: "activities",
        }
    }
    /// Activities with each keyword.
    pub(super) fn topics(records: &Records<'_>) -> Self {
        Self {
            categories: per_activity(records, "keywords", text),
            empty: "No keywords in these activities",
            note: Some("Activities can appear under more than one topic."),
            unit: "activities",
        }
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
/// Categories from the largest count to the smallest, then by label.
fn ranked(counts: impl IntoIterator<Item = (String, usize)>) -> Vec<Category> {
    let mut categories = counts.into_iter().map(|(label, count)| Category { label, count }).collect::<Vec<_>>();
    categories.sort_by_cached_key(|category| (Reverse(category.count), category.label.to_lowercase(), category.label.clone()));
    categories
}
/// A stored name such as `on-track` as people read it: "On track".
fn sentence_case(name: &str) -> String {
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
