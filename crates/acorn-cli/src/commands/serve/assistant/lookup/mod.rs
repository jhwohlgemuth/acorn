//! Lookups in public research registries for the assistant service.
//!
//! The service checks every question before it comes here. Each registry has a fixed address, and only the fields that help to recognize a record
//! are returned.
use acorn::{
    io::api::{citeas, handle, openalex, orcid, osti, ror, swhid, Configuration, Params, UnknownIdentifier},
    param,
};
use acorn_assistant::{Lookup, LookupError, LookupReply, Lookups};
use acorn_schema::pid::{Handle, PersistentIdentifierParse, SWHID};
use color_eyre::eyre::Report;
use serde_json::{json, Value};
use tracing::debug;

/// Most candidates returned for one question.
const MAX_CANDIDATES: usize = 5;
/// The registries that ACORN has clients for.
#[derive(Debug)]
pub(super) struct Registries;
impl Lookups for Registries {
    fn find(&self, lookup: Lookup) -> LookupReply<'_> {
        Box::pin(async move {
            let source = lookup.source();
            Self::ask(lookup).await.map_err(|why| {
                debug!("{source} gave no answer");
                if why.downcast_ref::<UnknownIdentifier>().is_some() {
                    LookupError::Missing
                } else {
                    LookupError::Failed
                }
            })
        })
    }
}
impl Registries {
    async fn ask(lookup: Lookup) -> Result<Value, Report> {
        match lookup {
            | Lookup::FindDoeSoftware { query } => {
                let options = osti::Options {
                    limit: MAX_CANDIDATES,
                    ..osti::Options::default().with_query(query)
                };
                osti::search(&options).await.map(|response| software(&response))
            }
            | Lookup::FindOrganization { organization } => {
                let options = ror::Options::from_env().with_params(vec![param!(FieldList, "query", organization.as_str())]);
                ror::search(&options).await.map(|response| organizations(&response))
            }
            | Lookup::FindPerson(person) => {
                let fields = [
                    ("family-name", Some(person.family_name)),
                    ("given-names", person.given_names),
                    ("affiliation-org-name", person.organization),
                ];
                let terms = fields.map(|(name, value)| (name, value.map(|value| phrase(&value))));
                let pairs = terms.iter().filter_map(|(name, value)| value.as_deref().map(|value| (*name, value)));
                let query = acorn::io::api::Param::from_query_pair("q", pairs.collect());
                let found = orcid::search(&orcid::Options::from_env().with_params(vec![query])).await;
                found.map(|response| people(&response))
            }
            | Lookup::FindWork { title } => {
                let found = openalex::search(&openalex::Options::from_env(), &title, MAX_CANDIDATES).await;
                found.map(|works| publications(&works))
            }
            | Lookup::GetCitation { doi } => {
                let params = Params::new().with_required_template("identifier", &doi).build();
                let found = citeas::search(&citeas::Options::from_env().with_params(params)).await;
                found.map(|citations| citation(&citations))
            }
            | Lookup::ResolveIdentifier { identifier } if identifier.starts_with("swh:") => {
                let found = swhid::resolve(&SWHID::from_string(&identifier)).await;
                found.map(|record| json!({"exists": true, "leads_to": record.get("browse_url")}))
            }
            | Lookup::ResolveIdentifier { identifier } => {
                let found = handle::resolve(&Handle::from_string(&identifier)).await;
                found.map(|record| json!({"exists": true, "leads_to": record.public_urls()}))
            }
        }
    }
}
/// Return the first citation, which is in APA style.
fn citation(found: &citeas::Citations) -> Value {
    json!({
        "citation": found.citations.first().map(|citation| citation.text.as_str()),
        "title": found.metadata.title,
        "year": found.metadata.year,
    })
}
fn organizations(response: &ror::SearchResponse) -> Value {
    let records = response.items.iter().take(MAX_CANDIDATES).map(|record| {
        let is_shown = |name: &&ror::NameField| name.types.iter().any(|kind| matches!(kind, ror::OrganizationNameType::RorDisplay));
        let name = record.names.iter().find(is_shown).or(record.names.first());
        let place = record.locations.first().map(|location| &location.details);
        json!({
            "country": place.map(|place| place.country_name.as_str()),
            "name": name.map(|name| name.value.as_str()),
            "place": place.map(|place| place.name.as_str()),
            "ror": record.identifier,
        })
    });
    json!({"candidates": records.collect::<Vec<_>>(), "total": response.number_of_results})
}
fn people(response: &orcid::SearchResponse) -> Value {
    let records = response.results.iter().take(MAX_CANDIDATES).map(|person| {
        let organizations = person.institution_names.iter().flatten().take(MAX_CANDIDATES);
        json!({
            "name": person.display_name(),
            "orcid": person.orcid_id,
            "organizations": organizations.collect::<Vec<_>>(),
        })
    });
    json!({"candidates": records.collect::<Vec<_>>(), "total": response.num_found})
}
/// Quote a value so that the registry reads it as words, not as a part of its query language.
fn phrase(value: &str) -> String {
    let words = value.replace(['"', '\\'], " ");
    format!("\"{}\"", words.trim())
}
fn publications(works: &[openalex::Work]) -> Value {
    let records = works.iter().map(|work| {
        let authors = work.authorships.iter().take(MAX_CANDIDATES).map(|authorship| {
            let organizations = authorship
                .institutions
                .iter()
                .map(|institution| json!({"name": institution.display_name, "ror": institution.ror}));
            json!({
                "name": authorship.author.display_name,
                "orcid": authorship.author.orcid,
                "organizations": organizations.take(2).collect::<Vec<_>>(),
            })
        });
        json!({
            "authors": authors.collect::<Vec<_>>(),
            "authors_total": work.authorships.len(),
            "date": work.publication_date,
            "doi": work.doi,
            "kind": work.kind,
            "title": work.title,
        })
    });
    json!({"candidates": records.collect::<Vec<_>>()})
}
fn software(response: &osti::SearchResponse) -> Value {
    let projects = match &response.results {
        | osti::SearchResults::Projects(projects) => projects.as_slice(),
        | _ => &[],
    };
    let records = projects.iter().take(MAX_CANDIDATES).map(|project| {
        json!({
            "date": project.release_date,
            "doi": project.doi,
            "repository": project.repository_link,
            "title": project.software_title,
        })
    });
    json!({"candidates": records.collect::<Vec<_>>(), "total": response.project_total})
}

#[cfg(test)]
mod tests;
