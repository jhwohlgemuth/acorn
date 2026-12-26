//! References: the works that projects name by persistent identifier, once each and numbered.
use super::{Block, Href};
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use acorn_schema::pid::{Identifier, PID};
use acorn_schema::standard::rads::{ResearchActivity, ResearchOutput};
use acorn_schema::OneOrMany;

/// A publication, dataset, book, patent or software release that a project names.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reference {
    /// Its persistent identifier or address, in the standard form.
    pub identifier: Identifier,
    /// Number on the slides, from one.
    pub number: usize,
    /// Titles of the projects that name it.
    pub projects: Vec<String>,
    /// Title or citation, when the record has one.
    pub title: Option<String>,
}
impl Reference {
    /// References of several projects in order, one for each work however its identifier is written.
    /// ### Example
    /// ```rust
    /// use acorn_export::deck::Reference;
    /// use acorn_schema::standard::rads::ResearchActivity;
    ///
    /// let mut activity = ResearchActivity::init().title("Waves".to_string()).build();
    /// activity.meta.doi = Some(vec!["10.1234/ABC".to_string(), "https://doi.org/10.1234/abc".to_string()].into());
    /// let references = Reference::collect([&activity]);
    /// assert_eq!(references.len(), 1);
    /// assert_eq!(references[0].href().unwrap().as_str(), "https://doi.org/10.1234/ABC");
    /// ```
    pub fn collect<'a>(activities: impl IntoIterator<Item = &'a ResearchActivity>) -> Vec<Self> {
        let named = activities.into_iter().flat_map(|activity| {
            Self::named(activity)
                .into_iter()
                .map(|(identifier, title)| (identifier, title, activity.title.clone()))
        });
        named.fold(Vec::new(), |mut found: Vec<Self>, (identifier, title, project)| {
            let key = identifier.identity_key();
            let number = found.len().saturating_add(1);
            match found.iter_mut().find(|reference| reference.key() == key) {
                | Some(known) => {
                    known.title = known.title.take().or(title);
                    if !known.projects.contains(&project) {
                        known.projects.push(project);
                    }
                }
                | None => {
                    let projects = Vec::from([project]);
                    found.push(Self {
                        identifier,
                        number,
                        projects,
                        title,
                    });
                }
            }
            found
        })
    }
    /// Fields of a project that list works, each with the kind of identifier it holds.
    fn fields(activity: &ResearchActivity) -> [(&'static str, PID, &Option<OneOrMany<String>>); 6] {
        let meta = &activity.meta;
        [
            ("meta.doi", PID::DOI, &meta.doi),
            ("meta.publications", PID::Unknown, &meta.publications),
            ("meta.books", PID::ISBN, &meta.books),
            ("meta.patents", PID::Patent, &meta.patents),
            ("meta.swhid", PID::SWHID, &meta.swhid),
            ("meta.handle", PID::Handle, &meta.handle),
        ]
    }
    /// Identifiers of one project with a title for the ones that have it: its own fields first, then its text.
    fn named(activity: &ResearchActivity) -> Vec<(Identifier, Option<String>)> {
        let meta = &activity.meta;
        let listed = Self::fields(activity).into_iter().flat_map(|(_, kind, values)| {
            let values = values.iter().flat_map(OneOrMany::iter);
            values.filter_map(move |value| Self::read(kind.clone(), value).map(|identifier| (identifier, citation(value))))
        });
        let outputs = meta.outputs.iter().flat_map(OneOrMany::iter);
        let outputs = outputs.filter_map(|output| Self::read_output(output).map(|identifier| (identifier, Some(titled(output)))));
        let written = activity.sections.iter().flat_map(|sections| {
            let lists = [
                Some(&sections.approach),
                Some(&sections.impact),
                sections.achievement.as_ref(),
                sections.capabilities.as_ref(),
            ];
            let lists = lists.into_iter().flatten().flatten();
            let texts = [&sections.mission, &sections.challenge].into_iter().chain(lists);
            texts
                .flat_map(|text| Self::in_text(text))
                .map(|identifier| (identifier, None))
                .collect::<Vec<_>>()
        });
        listed.chain(outputs).chain(written).collect()
    }
    /// Works named in prose, by identifiers that cannot be mistaken for another number.
    fn in_text(text: &str) -> Vec<Identifier> {
        let kinds = [PID::ARK, PID::Arxiv, PID::DOI, PID::Handle, PID::SWHID];
        kinds
            .iter()
            .flat_map(|kind| kind.find_all(text))
            .filter_map(|identifier| identifier.normalized())
            .collect()
    }
    /// The identifier in a field, of the field's own kind when it has one.
    fn read(kind: PID, value: &str) -> Option<Identifier> {
        let declared = Identifier {
            kind,
            value: value.to_string(),
        };
        declared.normalized().or_else(|| Identifier::new(value).normalized())
    }
    /// The identifier of an output: its DOI, or else the other one it has.
    fn read_output(output: &ResearchOutput) -> Option<Identifier> {
        let mut names = [&output.doi, &output.identifier].into_iter().flatten();
        names.find_map(|name| Self::read(PID::Unknown, name))
    }
    /// Address of the work, when its kind of identifier has one.
    pub fn href(&self) -> Option<Href> {
        self.identifier.url().as_deref().and_then(Href::parse)
    }
    /// Name of the reference in its presentation, for links to it.
    pub(super) fn id(&self) -> String {
        format!("reference-{}", self.number)
    }
    /// The same text for every way to write the identifier.
    pub fn key(&self) -> String {
        self.identifier.identity_key()
    }
    /// Where the text ends that names this work, for every place it does.
    pub(super) fn ends_in(&self, text: &str) -> Vec<usize> {
        let value = self.identifier.value.to_ascii_lowercase();
        let text = text.to_ascii_lowercase();
        let places = text
            .match_indices(&value)
            .map(|(start, found)| (start, start.saturating_add(found.len())));
        // `10.1234/ab` names neither `10.1234/abc` nor `10.1234/ab.2`, and `110.1234/ab` is another work.
        let whole = |(start, end): &(usize, usize)| {
            let before = text.get(..*start).unwrap_or_default();
            let after = text.get(*end..).unwrap_or_default();
            !before.ends_with(|letter: char| letter.is_ascii_alphanumeric()) && !continues(after)
        };
        places.filter(whole).map(|(_, end)| end).collect()
    }
    /// Number the references of a deck in the order they are listed, with one number for each work.
    pub(super) fn number<'a>(blocks: impl IntoIterator<Item = &'a mut Block>) {
        let listed = blocks.into_iter().filter_map(|block| match block {
            | Block::References(references) => Some(references),
            | _ => None,
        });
        listed.flatten().fold(Vec::<String>::new(), |mut keys, reference| {
            let key = reference.key();
            let known = keys.iter().position(|other| *other == key);
            let place = known.unwrap_or(keys.len());
            if known.is_none() {
                keys.push(key);
            }
            reference.number = place.saturating_add(1);
            keys
        });
    }
    /// The reference in words.
    pub fn text(&self) -> String {
        let title = self.title.as_ref().map(|title| format!("{title}. ")).unwrap_or_default();
        let named = title.contains(&self.identifier.value);
        format!("{title}{}", if named { "" } else { self.identifier.value.as_str() })
            .trim_end()
            .to_string()
    }
    /// How many values of each field that lists works are not references, because no identifier can be read in them.
    pub(super) fn unread(activity: &ResearchActivity) -> Vec<(&'static str, usize)> {
        let listed = Self::fields(activity).into_iter().map(|(field, kind, values)| {
            let values = values.iter().flat_map(OneOrMany::iter);
            (field, values.filter(|value| Self::read(kind.clone(), value).is_none()).count())
        });
        let outputs = activity.meta.outputs.iter().flat_map(OneOrMany::iter);
        let outputs = outputs.filter(|output| Self::read_output(output).is_none()).count();
        listed.chain([("meta.outputs", outputs)]).filter(|(_, count)| *count > 0).collect()
    }
}
/// A field that holds more than an identifier is a citation.
fn citation(value: &str) -> Option<String> {
    let words = value.split_whitespace().count();
    (words > 3).then(|| value.trim().trim_end_matches('.').to_string())
}
/// Whether the text after an identifier makes it a longer one, as `.2` and `/v1` do; a sign that ends a sentence does not.
fn continues(after: &str) -> bool {
    let joins = |letter: char| matches!(letter, '-' | '.' | '/' | ':' | '_' | '#' | '%' | '&' | '=' | '?' | '~');
    let rest = after.trim_start_matches('/');
    rest.strip_prefix(joins)
        .unwrap_or(rest)
        .starts_with(|letter: char| letter.is_alphanumeric())
}
fn titled(output: &ResearchOutput) -> String {
    let title = output.title.trim_end_matches('.');
    output
        .publication_year
        .map_or_else(|| title.to_string(), |year| format!("{title} ({year})"))
}

#[cfg(test)]
mod tests;
