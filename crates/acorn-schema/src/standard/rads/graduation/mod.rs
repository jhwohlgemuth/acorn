//! Rules that turn logbook entries into typed research-activity metadata.
//!
//! | Entry | States | Target |
//! | --- | --- | --- |
//! | Administration, event `other` | `classification` | `meta.classification` |
//! | Administration, event `other` | Items `Start date:` and `End date:` | `meta.typedDates` |
//! | Administration, event `other` | Items `License:` and `Rights:` | `meta.rights` |
//! | Funding | Item `Funder:`, with any number of `Award:` items | `meta.funders` |
//! | Personnel | The summary, as a name | `meta.contributors` |
//!
//! An entry proposes a value for one target. A classification entry proposes only its classification, whatever its items say.
//! An entry whose labelled values are incomplete, repeated, unreadable or meant for two targets proposes nothing.
use super::logbook::{ActivityEntry, LogbookCategory, LogbookEventType};
use super::output::{Award, Funding};
use super::{ActivityContributor, ActivityDateType, MetadataField, ResearchActivityMetadata, StructuredRights, TypedActivityDate};
use crate::ClassificationLevel;
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use acorn_core::util::StringConversion;
use jiff::Timestamp;
use strum::{AsRefStr, Display};

/// Typed value that one logbook entry states for one metadata field.
#[derive(Clone, Debug)]
pub(super) enum Assertion {
    Classification(ClassificationLevel),
    Contributor(ActivityContributor),
    Dates(Vec<TypedActivityDate>),
    Funder(Funding),
    Rights(Vec<StructuredRights>),
}
/// Label of an entry item that states a value, written before a colon.
#[derive(AsRefStr, Clone, Copy, Debug, Display)]
enum ItemLabel {
    Award,
    #[strum(to_string = "End date")]
    EndDate,
    Funder,
    License,
    Rights,
    #[strum(to_string = "Start date")]
    StartDate,
}
impl ActivityEntry {
    /// The one typed value that this entry proposes for the metadata of its activity.
    ///
    /// A reviewer accepts a whole entry, so an entry never proposes values for two fields.
    pub(super) fn assertion(&self) -> Option<Assertion> {
        match (self.category, self.event_type) {
            | (LogbookCategory::Administration, Some(LogbookEventType::Other)) => {
                let classification = self.classification.clone().map(Assertion::Classification);
                classification.or_else(|| self.stated_dates().xor(self.stated_rights()))
            }
            | (LogbookCategory::Funding, _) => self.stated_funder(),
            | (LogbookCategory::Personnel, _) => Some(Assertion::Contributor(ActivityContributor::from(self.summary.clone()))),
            | _ => None,
        }
    }
    /// Values of the items that start with a label and a colon, in any letter case.
    fn labelled(&self, label: ItemLabel) -> Vec<&str> {
        let items = self.items.iter().flatten().filter_map(|item| item.split_once(':'));
        items
            .filter(|(name, _)| name.trim().eq_ignore_ascii_case(label.as_ref()))
            .map(|(_, value)| value.trim())
            .collect()
    }
    fn stated_dates(&self) -> Option<Assertion> {
        let (starts, ends) = (self.labelled(ItemLabel::StartDate), self.labelled(ItemLabel::EndDate));
        let is_readable = starts.iter().chain(&ends).all(|date| date.to_complete_date().is_some());
        let is_single = matches!((starts.len(), ends.len()), (0, 1) | (1, 0 | 1));
        let is_ordered = starts.iter().zip(&ends).all(|(start, end)| start <= end);
        let started = starts.into_iter().map(|date| (ActivityDateType::StartDate, date));
        let ended = ends.into_iter().map(|date| (ActivityDateType::EndDate, date));
        let dates = started.chain(ended).map(|(date_type, date)| TypedActivityDate {
            date_type,
            date: format!("{date}T00:00:00Z"),
            information: None,
        });
        (is_readable && is_single && is_ordered).then(|| Assertion::Dates(dates.collect()))
    }
    fn stated_funder(&self) -> Option<Assertion> {
        let numbers = self.labelled(ItemLabel::Award);
        let is_complete = numbers.iter().all(|number| !number.is_empty());
        let awards = numbers.into_iter().map(|number| Award::init().identifier(number).build()).collect();
        match self.labelled(ItemLabel::Funder).as_slice() {
            | [name] if is_complete && !name.is_empty() => Some(Assertion::Funder(Funding::init().name(*name).awards(awards).build())),
            | _ => None,
        }
    }
    fn stated_rights(&self) -> Option<Assertion> {
        let (licenses, statements) = (self.labelled(ItemLabel::License), self.labelled(ItemLabel::Rights));
        let is_readable = licenses.iter().chain(&statements).all(|value| !value.is_empty());
        let is_single = matches!((licenses.len(), statements.len()), (0, 1) | (1, 0 | 1));
        let licensed = licenses
            .into_iter()
            .map(|value| StructuredRights::init().rights_identifier(value).build());
        let stated = statements.into_iter().map(|value| StructuredRights::init().rights(value).build());
        (is_readable && is_single).then(|| Assertion::Rights(licensed.chain(stated).collect()))
    }
}
impl Assertion {
    /// Metadata field that the value belongs to.
    pub(super) fn target(&self) -> MetadataField {
        match self {
            | Self::Classification(_) => MetadataField::Classification,
            | Self::Contributor(_) => MetadataField::Contributors,
            | Self::Dates(_) => MetadataField::TypedDates,
            | Self::Funder(_) => MetadataField::Funders,
            | Self::Rights(_) => MetadataField::Rights,
        }
    }
    /// Text that a reviewer reads before accepting the value.
    pub(super) fn value(&self) -> String {
        match self {
            | Self::Classification(level) => level.to_string(),
            | Self::Contributor(contributor) => contributor.name.clone(),
            | Self::Dates(dates) => {
                let items = dates.iter().map(|date| format!("{}: {}", date.label(), date.day()));
                items.collect::<Vec<_>>().join("; ")
            }
            | Self::Funder(funder) => {
                let awards = funder.awards.iter().map(|award| format!("; {}: {}", ItemLabel::Award, award.identifier));
                format!("{}: {}{}", ItemLabel::Funder, funder.name, awards.collect::<String>())
            }
            | Self::Rights(rights) => {
                let licenses = rights
                    .iter()
                    .filter_map(|value| value.rights_identifier.as_ref())
                    .map(|value| format!("{}: {value}", ItemLabel::License));
                let statements = rights
                    .iter()
                    .filter_map(|value| value.rights.as_ref())
                    .map(|value| format!("{}: {value}", ItemLabel::Rights));
                licenses.chain(statements).collect::<Vec<_>>().join("; ")
            }
        }
    }
}
impl ResearchActivityMetadata {
    /// Add an accepted value. A value that contradicts the record is an error that names what the record holds.
    pub(super) fn accept(self, assertion: Assertion) -> Result<Self, String> {
        match assertion {
            | Assertion::Classification(level) => Ok(self.accept_classification(level)),
            | Assertion::Contributor(contributor) => self.accept_contributor(contributor),
            | Assertion::Dates(dates) => dates.into_iter().try_fold(self, Self::accept_date),
            | Assertion::Funder(funder) => self.accept_funder(funder),
            | Assertion::Rights(rights) => rights.into_iter().try_fold(self, Self::accept_right),
        }
    }
    /// Keep the higher level, so an entry that a later one superseded can still be accepted.
    fn accept_classification(self, level: ClassificationLevel) -> Self {
        let classification = self.classification.into_iter().chain([level]).max();
        Self { classification, ..self }
    }
    fn accept_contributor(self, contributor: ActivityContributor) -> Result<Self, String> {
        let name = ActivityContributor::comparable_name(&contributor.name);
        let stored = self.contributors.iter().flat_map(|values| values.iter());
        match stored.filter(|stored| ActivityContributor::comparable_name(&stored.name) == name).count() {
            | 0 => {
                let contributors = self.contributors.unwrap_or_default().append(contributor);
                Ok(Self {
                    contributors: Some(contributors),
                    ..self
                })
            }
            | 1 => Ok(self),
            | _ => Err(format!("the record has several contributors named {}", contributor.name)),
        }
    }
    fn accept_date(self, date: TypedActivityDate) -> Result<Self, String> {
        let stored = self.typed_dates.iter().flat_map(|values| values.iter());
        let (same, others): (Vec<_>, Vec<_>) = stored.partition(|stored| stored.date_type == date.date_type);
        let instant = |value: &TypedActivityDate| value.date.parse::<Timestamp>().ok();
        let agrees = |stored: &TypedActivityDate| stored.day() == date.day() || instant(stored) == instant(&date);
        let is_reversed = |stored: &TypedActivityDate| match (&stored.date_type, &date.date_type) {
            | (ActivityDateType::StartDate, ActivityDateType::EndDate) => stored.day() > date.day(),
            | (ActivityDateType::EndDate, ActivityDateType::StartDate) => stored.day() < date.day(),
            | _ => false,
        };
        let different = same.iter().find(|stored| !agrees(stored));
        let reversed = others.iter().find(|stored| is_reversed(stored));
        match (different, reversed) {
            | (None, _) if !same.is_empty() => Ok(self),
            | (None, None) => {
                let typed_dates = self.typed_dates.unwrap_or_default().append(date);
                Ok(Self {
                    typed_dates: Some(typed_dates),
                    ..self
                })
            }
            | (Some(stored), _) => Err(format!("the record has {} {}, not {}", stored.label(), stored.day(), date.day())),
            | (None, Some(stored)) => {
                let (held, stated) = (stored.day(), date.day());
                Err(format!(
                    "the record has {} {held}, which does not fit {} {stated}",
                    stored.label(),
                    date.label()
                ))
            }
        }
    }
    fn accept_funder(self, funder: Funding) -> Result<Self, String> {
        let name = funder.name.normalized();
        let is_same = |stored: &Funding| stored.name.normalized() == name;
        let holds = |stored: &Funding, award: &Award| {
            let number = Award::comparable_number(&award.identifier);
            stored.awards.iter().any(|held| Award::comparable_number(&held.identifier) == number)
        };
        let stored = self.funders.clone().into_iter().flatten().collect::<Vec<_>>();
        let (same, others): (Vec<_>, Vec<_>) = stored.iter().partition(|stored| is_same(stored));
        let is_known = |award: &Award| same.iter().any(|stored| holds(stored, award));
        let credited = funder.awards.iter().filter(|award| !is_known(award));
        let disputed = credited
            .clone()
            .find_map(|award| others.iter().find(|other| holds(other, award)).map(|other| (award, *other)));
        match (disputed, same.len()) {
            | (Some((award, other)), _) => Err(format!("the record credits award {} to {}", award.identifier, other.name)),
            | (None, 0) => {
                let funders = self.funders.unwrap_or_default().append(funder);
                Ok(Self {
                    funders: Some(funders),
                    ..self
                })
            }
            | (None, 1) => {
                let added = credited.cloned().collect::<Vec<_>>();
                let extended = stored.iter().cloned().map(|stored| match is_same(&stored) {
                    | true => {
                        let awards = stored.awards.iter().cloned().chain(added.clone()).collect();
                        Funding { awards, ..stored }
                    }
                    | false => stored,
                });
                let funders = if added.is_empty() { self.funders } else { Some(extended.collect()) };
                Ok(Self { funders, ..self })
            }
            | (None, _) => Err(format!("the record has several funders named {}", funder.name)),
        }
    }
    fn accept_right(self, right: StructuredRights) -> Result<Self, String> {
        let stored = self.rights.clone().into_iter().flatten().collect::<Vec<_>>();
        let license = |value: &StructuredRights| StructuredRights::license_key(value.rights_identifier.as_deref(), value.rights_uri.as_deref());
        let statement = |value: &StructuredRights| value.rights.as_ref().map(|value| value.normalized());
        let stated = license(&right);
        let licensed = stored.iter().find(|stored| license(stored).is_some());
        let is_known = stored.iter().any(|stored| match stated.is_some() {
            | true => license(stored) == stated,
            | false => statement(stored) == statement(&right),
        });
        match (is_known, licensed.filter(|_| stated.is_some())) {
            | (true, _) => Ok(self),
            | (false, Some(stored)) => {
                let license = stored
                    .rights_identifier
                    .as_ref()
                    .or(stored.rights_uri.as_ref())
                    .cloned()
                    .unwrap_or_default();
                Err(format!(
                    "the record has license {license}, not {}",
                    right.rights_identifier.unwrap_or_default()
                ))
            }
            | (false, None) => {
                let rights = self.rights.unwrap_or_default().append(right);
                Ok(Self {
                    rights: Some(rights),
                    ..self
                })
            }
        }
    }
}
impl TypedActivityDate {
    /// Calendar day as the author wrote it, or the whole text when it does not start with one.
    fn day(&self) -> &str {
        self.date.as_day().unwrap_or(&self.date)
    }
    /// Item label that states a date of this type.
    fn label(&self) -> ItemLabel {
        match self.date_type {
            | ActivityDateType::EndDate => ItemLabel::EndDate,
            | _ => ItemLabel::StartDate,
        }
    }
}

#[cfg(all(test, feature = "std"))]
mod tests;
