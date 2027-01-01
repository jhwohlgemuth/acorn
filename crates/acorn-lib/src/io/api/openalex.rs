//! OpenAlex API access and research-output enrichment
//!
//! OpenAlex is used as a structured scholarly metadata provider. It complements
//! CiteAs, whose current ACORN integration remains focused on rendered citation
//! lookup rather than workflow enrichment.
use crate::io::api::{is_success, Configuration, Endpoint, NoFallback, Param, Params, RemoteResource};
use crate::io::enrichment::{Enrich, ResearchOutputMetadata};
use crate::io::http::{HttpService, ReqwestHttpService};
use crate::io::{workflow, ApiResult};
use crate::util::constants::app::{DEFAULT_OPENALEX_DOMAIN, OPENALEX_SEARCH_FIELDS, OPENALEX_WORK_FIELDS};
use crate::util::constants::env::{OPENALEX_API_HOST, OPENALEX_API_KEY};
use acorn_core::options::{ApiExtension, ApiOptions};
use acorn_core::prelude::{format, String, ToString, Vec};
use acorn_core::util::merge_unique_by;
use acorn_core::{Location, Noul};
use acorn_schema::pid::{PersistentIdentifierParse, DOI};
use acorn_schema::standard::rads::output::{Access, Affiliation, Award, Contributor, Funding};
use acorn_schema::standard::rads::ResearchOutput;
use acorn_schema::Website;
use async_trait::async_trait;
use color_eyre::eyre::eyre;
use futures::stream::{self, StreamExt};
use serde::{Deserialize, Serialize};

/// Options for one OpenAlex work lookup.
pub type Options = ApiOptions<Extension, Param>;
/// A compact OpenAlex author identity.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Author {
    /// OpenAlex author identifier.
    pub id: String,
    /// Author display name.
    pub display_name: String,
    /// ORCID URL, when known.
    pub orcid: Option<String>,
}
/// An author-work relationship returned by OpenAlex.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Authorship {
    /// Author identity.
    pub author: Author,
    /// Position in the byline.
    pub author_position: String,
    /// Whether the author is identified as corresponding.
    pub is_corresponding: bool,
    /// Institutions asserted for this work.
    #[serde(default)]
    pub institutions: Vec<Institution>,
}
/// OpenAlex-specific API option defaults.
#[derive(Clone, Debug, Default)]
pub struct Extension;
/// Funding award data associated with an OpenAlex work.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Grant {
    /// OpenAlex funder identifier.
    pub funder: Option<String>,
    /// Funder display name.
    pub funder_display_name: Option<String>,
    /// Provider-supplied award identifier.
    pub award_id: Option<String>,
}
/// A compact OpenAlex institution identity.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Institution {
    /// OpenAlex institution identifier.
    pub id: String,
    /// Institution display name.
    pub display_name: String,
    /// ROR URL, when known.
    pub ror: Option<String>,
}
/// A keyword inferred by OpenAlex.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Keyword {
    /// Keyword display value.
    pub display_name: String,
    /// Relevance score from zero to one.
    pub score: Noul,
}
/// Open-access metadata associated with a work.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct OpenAccess {
    /// Whether an open copy is known.
    pub is_oa: bool,
    /// OpenAlex access classification.
    pub oa_status: String,
    /// Best known open URL.
    pub oa_url: Option<String>,
}
/// OpenAlex-backed workflow enrichment provider.
#[derive(Clone, Debug)]
pub struct Provider {
    options: Options,
}
/// Works that OpenAlex found for a title, best match first.
#[derive(Clone, Debug, Default, Deserialize)]
struct SearchResponse {
    #[serde(default)]
    results: Vec<serde_json::Value>,
}
/// An OpenAlex work record used by ACORN enrichment.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Work {
    /// OpenAlex work identifier.
    pub id: String,
    /// Canonical DOI URL, when known.
    pub doi: Option<String>,
    /// Work title.
    pub title: String,
    /// OpenAlex work type.
    #[serde(rename = "type")]
    pub kind: String,
    /// ISO 8601 publication date.
    pub publication_date: Option<String>,
    /// Work-specific author and affiliation assertions.
    #[serde(default)]
    pub authorships: Vec<Authorship>,
    /// Funding awards associated with the work.
    #[serde(default)]
    pub grants: Vec<Grant>,
    /// Open-access summary.
    pub open_access: Option<OpenAccess>,
    /// Version-of-record or primary location.
    pub primary_location: Option<WorkLocation>,
    /// Best available open-access location.
    pub best_oa_location: Option<WorkLocation>,
    /// OpenAlex keywords and their relevance scores.
    #[serde(default)]
    pub keywords: Vec<Keyword>,
}
/// A publication or repository location.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WorkLocation {
    /// Landing-page URL.
    pub landing_page_url: Option<String>,
    /// Direct PDF URL.
    pub pdf_url: Option<String>,
    /// License identifier asserted for this location.
    pub license: Option<String>,
}
impl From<Institution> for Affiliation {
    fn from(institution: Institution) -> Self {
        Affiliation::init().name(institution.display_name).maybe_ror(institution.ror).build()
    }
}
impl From<Authorship> for Contributor {
    fn from(authorship: Authorship) -> Self {
        Contributor::init()
            .name(authorship.author.display_name)
            .maybe_orcid(
                authorship
                    .author
                    .orcid
                    .map(|value| value.rsplit('/').next().unwrap_or(&value).to_string()),
            )
            .corresponding(authorship.is_corresponding)
            .position(authorship.author_position)
            .affiliations(authorship.institutions.into_iter().map(Affiliation::from).collect())
            .build()
    }
}
impl ApiExtension for Extension {
    fn default_domain() -> String {
        DEFAULT_OPENALEX_DOMAIN.to_string()
    }
    fn env_token_var() -> &'static str {
        OPENALEX_API_KEY
    }
    fn env_domain_var() -> &'static str {
        OPENALEX_API_HOST
    }
}
impl From<Grant> for Option<Funding> {
    fn from(grant: Grant) -> Self {
        grant.funder_display_name.map(|name| {
            let awards = grant
                .award_id
                .filter(|value| !value.trim().is_empty())
                .map(|identifier| vec![Award::init().identifier(identifier).build()])
                .unwrap_or_default();
            Funding::init().name(name).awards(awards).build()
        })
    }
}
#[async_trait]
impl<T> Enrich<(Location, T)> for Provider
where
    T: ResearchOutputMetadata + 'static,
{
    type Output = ApiResult<workflow::EnrichmentResult<T>>;
    async fn enrich(&self, (_, data): (Location, T)) -> Self::Output {
        let result = stream::iter(data.publication_identifiers())
            .fold(
                workflow::EnrichmentResult {
                    data: data.research_outputs(),
                    conflicts: Vec::new(),
                    decisions: Vec::new(),
                    failures: Vec::new(),
                    report: None,
                },
                |result, identifier| async move {
                    let normalized = DOI::format(&identifier);
                    match normalized.is_empty() {
                        | true => result,
                        | false => {
                            let record = work(&self.options.clone().with_identifier(normalized.clone())).await;
                            merge_work_result(result, normalized, record)
                        }
                    }
                },
            )
            .await;
        Ok(workflow::EnrichmentResult {
            data: data.with_research_outputs(result.data),
            conflicts: result.conflicts,
            decisions: result.decisions,
            failures: result.failures,
            report: None,
        })
    }
}
impl Provider {
    /// Create a provider using base request options.
    pub fn new(options: Options) -> Self {
        Self { options }
    }
    /// Create a provider from environment configuration.
    pub fn from_env() -> Self {
        Self::new(Options::from_env())
    }
}
impl From<Work> for ResearchOutput {
    fn from(work: Work) -> Self {
        let contributors = work.authorships.into_iter().map(Contributor::from).collect::<Vec<_>>();
        let funding = work.grants.into_iter().filter_map(Option::<Funding>::from).collect::<Vec<_>>();
        let websites = merge_unique_by(
            work.primary_location
                .as_ref()
                .into_iter()
                .flat_map(|location| location.websites("Primary location")),
            work.best_oa_location
                .as_ref()
                .into_iter()
                .flat_map(|location| location.websites("Open-access location")),
            |left, right| left.url == right.url,
        );
        let access = work.open_access.map(|value| {
            Access::init()
                .open(value.is_oa)
                .status(value.oa_status)
                .maybe_url(value.oa_url)
                .maybe_license(work.best_oa_location.and_then(|location| location.license))
                .build()
        });
        ResearchOutput::init()
            .identifier(work.id)
            .maybe_doi(work.doi.map(|value| DOI::format(&value)))
            .title(work.title)
            .kind(work.kind)
            .maybe_publication_year(
                work.publication_date
                    .as_ref()
                    .and_then(|value| value.split('-').next()?.parse::<i32>().ok()),
            )
            .maybe_contributors((!contributors.is_empty()).then_some(contributors))
            .maybe_funding((!funding.is_empty()).then_some(funding))
            .maybe_websites((!websites.is_empty()).then_some(websites))
            .keywords(work.keywords.into_iter().map(|value| value.display_name).collect())
            .maybe_access(access)
            .build()
    }
}
impl WorkLocation {
    fn websites(&self, description: &str) -> Vec<Website> {
        let Self {
            landing_page_url, pdf_url, ..
        } = self;
        merge_unique_by(
            [],
            [landing_page_url, pdf_url]
                .into_iter()
                .flatten()
                .map(|url| Website::at(url).description(description).build()),
            |left, right| left.url == right.url,
        )
    }
}
pub(crate) fn merge_work_result(
    result: workflow::EnrichmentResult<Vec<ResearchOutput>>,
    identifier: String,
    record: ApiResult<Work>,
) -> workflow::EnrichmentResult<Vec<ResearchOutput>> {
    match record {
        | Ok(record) => {
            let candidate = ResearchOutput::from(record);
            let exists = result
                .data
                .iter()
                .filter_map(|output| output.doi.as_ref())
                .any(|doi| DOI::format(doi).eq_ignore_ascii_case(&identifier));
            let data = match exists {
                | true => result
                    .data
                    .into_iter()
                    .map(
                        |output| match output.doi.as_ref().is_some_and(|doi| DOI::format(doi).eq_ignore_ascii_case(&identifier)) {
                            | true => output.merge(candidate.clone()),
                            | false => output,
                        },
                    )
                    .collect(),
                | false => result.data.into_iter().chain([candidate]).collect(),
            };
            workflow::EnrichmentResult { data, ..result }
        }
        | Err(why) => workflow::EnrichmentResult {
            failures: result.failures.into_iter().chain([format!("{identifier}: {why}")]).collect(),
            ..result
        },
    }
}
/// Find works whose title holds the words of `title`, best match first and at most `limit`.
pub async fn search(options: &Options, title: &str, limit: usize) -> ApiResult<Vec<Work>> {
    search_with(options, title, limit, &ReqwestHttpService::default()).await
}
/// Search through a bounded, credential-safe injectable transport.
///
/// Records that lack a title or an author's name are left out.
pub(crate) async fn search_with(options: &Options, title: &str, limit: usize, service: &(impl HttpService + Sync)) -> ApiResult<Vec<Work>> {
    // OpenAlex reads punctuation in a filter as syntax.
    let plain = title.replace(|letter: char| !letter.is_alphanumeric() && letter != '-' && letter != '\'', " ");
    let words = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    let template = Endpoint::from_template("openalex").map(|endpoint| endpoint.with_domain(options.domain()));
    match (words.is_empty(), template) {
        | (true, _) => Err(eyre!("An OpenAlex search requires words of a title")),
        | (false, Ok(endpoint)) => {
            let params = Params::new()
                .with_keyvalue("filter", Some(&format!("title.search:{words}")))
                .with_keyvalue("per-page", Some(&limit.to_string()))
                .with_keyvalue("select", Some(OPENALEX_SEARCH_FIELDS))
                .with_auth_secret(&options.token, None)
                .with_custom(options.params())
                .build();
            let response = endpoint
                .execute_resource(service, "search", Some(params), None, None, 4 * 1024 * 1024)
                .await;
            let found = endpoint.handle_response_or::<SearchResponse, NoFallback>(response, is_success);
            found.map_err(|why| eyre!("Failed to search OpenAlex — {why}")).map(|response| {
                let works = response.value.results.into_iter();
                works.filter_map(|work| serde_json::from_value(work).ok()).take(limit).collect()
            })
        }
        | (false, Err(why)) => Err(why),
    }
}
/// Retrieve one OpenAlex work using the DOI in `options`
pub async fn work(options: &Options) -> ApiResult<Work> {
    work_with(options, &ReqwestHttpService::default()).await
}
/// Retrieve a work through a bounded, credential-safe injectable transport.
pub(crate) async fn work_with(options: &Options, service: &(impl HttpService + Sync)) -> ApiResult<Work> {
    let template = "openalex";
    let action = "work";
    let identifier = options.identifier.as_ref().map(DOI::format).filter(|value| !value.is_empty());
    match identifier.ok_or_else(|| eyre!("An OpenAlex work lookup requires a DOI")) {
        | Ok(identifier) => {
            let params = Params::new()
                .with_required_template("identifier", &identifier)
                .with_keyvalue("select", Some(OPENALEX_WORK_FIELDS))
                .with_auth_secret(&options.token, None)
                .with_custom(options.params())
                .build();
            match Endpoint::from_template(template).map(|endpoint| endpoint.with_domain(options.domain())) {
                | Ok(endpoint) => {
                    let response = endpoint
                        .execute_resource(service, action, Some(params), None, None, 4 * 1024 * 1024)
                        .await;
                    endpoint
                        .handle_response_or::<Work, NoFallback>(response, is_success)
                        .map(|response| response.value)
                        .map_err(|why| eyre!("Failed to retrieve OpenAlex work — {why}"))
                }
                | Err(why) => Err(why),
            }
        }
        | Err(why) => Err(why),
    }
}
