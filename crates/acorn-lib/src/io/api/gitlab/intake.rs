//! Authorized GitLab work-item citation intake workflow.

use super::automation::ProcessRepositoryResponseExt;
use super::effects::Effect;
use super::webhook;
use super::{
    current_user, merge_request, project_details, project_member, repository_file, upsert_work_item_note, work_item, work_item_notes, HookActor,
    Note, Options, WorkItem,
};
use crate::analyzer::host::discovery::{discover_identifiers, group_artifacts, ArtifactCandidate, Candidate};
use crate::analyzer::host::license::LicenseCatalog;
use crate::io::api::citeas::{self, ToCitations};
use crate::io::api::{sluggify, Configuration};
use crate::io::database::{Provenance, StructuredMetadata};
use crate::io::workflow::{FileChange, FileChangeKind, ProcessRepositoryResponse};
use crate::io::ApiResult;
use crate::util::constants::app::{APPLICATION, WORK_ITEM_REPORT_MARKER};
use acorn_core::util::{MarkdownSupport, StringConversion};
use acorn_core::{Location, Repository};
use acorn_schema::pid::{Identifier, PersistentIdentifierParse, DOI, PID};
use acorn_schema::standard::cff::{self, Agent, Cff, Entity, IdentifierType, Person};
use acorn_schema::standard::rads::{
    ActivityContributor, ActivityDateType, ActivityOrganization, AgentIdentifier, MetadataField, StructuredRights, TypedActivityDate,
};
use acorn_schema::vocabulary::{VocabularyFuzzyMode, VocabularyKind};
use acorn_schema::OneOrMany;
use alloc::collections::BTreeSet;
use color_eyre::eyre::eyre;
use core::iter::once;
use data_encoding::HEXLOWER;
use futures::future::join_all;
use itertools::Itertools;
use ring::digest::{digest, SHA256};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};
use validator::ValidateUrl;

const MAINTAINER_ACCESS_LEVEL: u64 = 40;
/// Authorization result for one work-item command.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub enum Authorization {
    /// The command author created the work item.
    Creator,
    /// The command author is an effective project Maintainer or Owner.
    Maintainer,
    /// The command author is not allowed to start intake.
    Denied {
        /// Safe denial reason shown in the report.
        reason: String,
    },
}
/// One candidate's CFF readiness result.
#[derive(Clone, Debug, Serialize)]
pub struct ArtifactReport {
    /// Grouped artifact candidate.
    pub artifact: ArtifactCandidate,
    /// Complete CFF 1.2.0 metadata when available.
    pub cff: Option<Cff>,
    /// Required metadata fields that remain missing.
    pub missing: Vec<String>,
    /// Non-fatal enrichment failure, if any.
    pub enrichment_error: Option<String>,
}
/// Structured result of one authorized or denied work-item intake operation.
#[derive(Clone, Debug, Serialize)]
pub struct Report {
    /// Project-scoped work-item identifier.
    pub iid: u64,
    /// Stable creator identifier.
    pub creator_id: u64,
    /// Creator username observed for this operation.
    pub creator_username: String,
    /// Authorization decision.
    pub authorization: Authorization,
    /// Independently classified artifact candidates.
    pub candidates: Vec<ArtifactReport>,
}
impl ArtifactCandidate {
    async fn enrich(self, options: &Options) -> (Self, Option<String>) {
        let (candidate, repository_error) = match self.repository_cff(options).await {
            | Some(Ok(cff)) => (self.merge_cff(cff), None),
            | Some(Err(why)) => (self, Some(why)),
            | None => (self, None),
        };
        let (candidate, enrichment_error) = match candidate.identifiers.iter().find(|identifier| identifier.kind == PID::DOI) {
            | Some(identifier) if candidate.title.is_none() || candidate.authors.is_empty() => {
                match DOI::from_string(&identifier.value).to_citations(&citeas::Options::from_env()).await {
                    | Ok(citations) => (candidate.apply_citeas(citations), repository_error),
                    | Err(why) => (candidate, Some(repository_error.unwrap_or_else(|| why.to_string()))),
                }
            }
            | _ => (candidate, repository_error),
        };
        (candidate.enrich_repository(Some(options.clone())).await, enrichment_error)
    }
    async fn repository_cff(&self, options: &Options) -> Option<Result<Cff, String>> {
        match self.gitlab_repository(options.domain()).and_then(|repository| repository.project_path()) {
            | Some(project_path) => {
                let file_options = options.clone().with_identifier(project_path).with_path("CITATION.cff").with_sha("HEAD");
                match repository_file(&file_options).await {
                    | Ok(file) => Some(
                        file.decoded_content()
                            .map_err(|why| why.to_string())
                            .and_then(|content| String::from_utf8(content).map_err(|why| format!("Repository CITATION.cff is not UTF-8 — {why}")))
                            .and_then(|content| {
                                serde_norway::from_str::<Cff>(&content).map_err(|why| format!("Repository CITATION.cff is invalid — {why}"))
                            }),
                    ),
                    | Err(_) => None,
                }
            }
            | None => None,
        }
    }
    fn gitlab_repository(&self, domain: &str) -> Option<Repository> {
        self.canonical_url
            .iter()
            .map(String::as_str)
            .chain(self.websites.iter().filter_map(Candidate::url))
            .chain(
                self.identifiers
                    .iter()
                    .filter(|identifier| identifier.kind == PID::URL)
                    .map(|identifier| identifier.value.as_str()),
            )
            .filter_map(|value| Repository::from_remote(value, domain))
            .find(|repository| repository.is_gitlab())
    }
    fn merge_cff(self, cff: Cff) -> Self {
        let metadata = Self::from(cff);
        let observed = self.structured;
        let identifiers = self
            .identifiers
            .into_iter()
            .chain(metadata.identifiers)
            .fold(Vec::new(), |mut identifiers, identifier| {
                if !identifiers.contains(&identifier) {
                    identifiers.push(identifier);
                }
                identifiers
            });
        Self {
            identifiers,
            canonical_url: metadata.canonical_url.or(self.canonical_url),
            title: metadata.title.filter(|title| !title.trim().is_empty()).or(self.title),
            description: metadata.description.or(self.description),
            authors: if metadata.authors.is_empty() { self.authors } else { metadata.authors },
            provider_ids: self.provider_ids,
            provenance: self.provenance.into_iter().chain(metadata.provenance).unique().collect(),
            websites: self
                .websites
                .into_iter()
                .chain(metadata.websites)
                .unique_by(|candidate| candidate.url().unwrap_or_default().to_string())
                .collect(),
            keywords: VocabularyKind::Keywords.resolve(self.keywords.into_iter().chain(metadata.keywords), VocabularyFuzzyMode::Strict),
            sponsors: self.sponsors,
            partners: self.partners,
            related: self.related,
            technology: self.technology,
            contact: metadata.contact.or(self.contact),
            structured: metadata.structured,
        }
        .with_structured(observed)
    }
    pub(crate) fn apply_citeas(self, citations: citeas::Citations) -> Self {
        let metadata = citations.metadata;
        let title = (!metadata.title.trim().is_empty()).then_some(metadata.title);
        let keywords = VocabularyKind::Keywords.resolve(self.keywords.into_iter().chain(metadata.categories), VocabularyFuzzyMode::Strict);
        let authors = metadata
            .author
            .into_iter()
            .map(|author| format!("{} {}", author.given, author.family).trim().to_string())
            .filter(|author| !author.is_empty())
            .collect::<Vec<_>>();
        Self {
            canonical_url: (!metadata.url.trim().is_empty()).then_some(metadata.url),
            title: title.or(self.title),
            authors: if authors.is_empty() { self.authors } else { authors },
            keywords,
            ..self
        }
    }
    pub(crate) fn classify(self, enrichment_error: Option<String>) -> ArtifactReport {
        let missing = [
            self.identifiers.is_empty().then_some("Identifier"),
            self.title.as_deref().is_none_or(str::is_empty).then_some("Title"),
            self.authors.is_empty().then_some("Authors"),
        ]
        .into_iter()
        .flatten()
        .map(str::to_string)
        .collect::<Vec<_>>();
        let cff = missing.is_empty().then(|| self.citation(|| LicenseCatalog::read(None)));
        ArtifactReport {
            artifact: self,
            cff,
            missing,
            enrichment_error,
        }
    }
    /// Citation file with what this candidate states.
    fn citation(&self, licenses: impl FnOnce() -> LicenseCatalog) -> Cff {
        let doi = self
            .identifiers
            .iter()
            .find(|identifier| identifier.kind == PID::DOI)
            .map(|identifier| identifier.value.clone());
        let url = self.canonical_url.clone().or_else(|| {
            self.identifiers
                .iter()
                .find(|identifier| identifier.kind == PID::URL)
                .map(|identifier| identifier.value.clone())
        });
        let identifiers = self
            .identifiers
            .iter()
            .filter(|identifier| identifier.kind != PID::DOI)
            .map(|identifier| cff::Identifier {
                description: None,
                kind: cff_identifier_type(identifier),
                value: identifier.value.clone(),
            })
            .collect::<Vec<_>>();
        let typed = Map::from(self.structured.clone());
        let sources = self.stated_citations();
        let stated = sources.iter().flat_map(|cff| cff.authors.clone()).collect::<Vec<_>>();
        let people = typed_entries::<ActivityContributor>(&typed, MetadataField::Contributors);
        let dates = typed_entries::<TypedActivityDate>(&typed, MetadataField::TypedDates);
        let released = dates.iter().filter(|value| value.date_type == ActivityDateType::Issued);
        let (license, license_url) = self.stated_license(&typed, &sources, licenses);
        Cff {
            authors: self.authors.iter().map(|author| self.cff_author(author, &stated, &people)).collect(),
            date_released: released.exactly_one().ok().and_then(|value| value.date.as_day()).map(str::to_string),
            doi,
            identifiers: (!identifiers.is_empty()).then_some(identifiers),
            license,
            license_url,
            title: self.title.clone().unwrap_or_default(),
            url,
            ..Cff::default()
        }
    }
    /// Citation author for one of the author names. An ORCID is added only when the name belongs to exactly one person.
    fn cff_author(&self, name: &str, stated: &[Agent], people: &[ActivityContributor]) -> Agent {
        let stated_person = stated.iter().find_map(|agent| match agent {
            | Agent::Person(person) => Some(person).filter(|person| person_name(person) == name),
            | Agent::Entity(_) => None,
        });
        let is_entity = |agent: &Agent| matches!(agent, Agent::Entity(entity) if entity.name.trim() == name);
        match stated_person.is_none() && stated.iter().any(is_entity) {
            | true => Agent::Entity(entity_from_name(name)),
            | false => {
                let comparable = ActivityContributor::comparable_name(name);
                let is_same = |other: &str| ActivityContributor::comparable_name(other) == comparable;
                let is_only_author = self.authors.iter().filter(|author| is_same(author)).count() == 1;
                let matches = people.iter().filter(|person| is_same(&person.name)).collect::<Vec<_>>();
                let known = match matches.as_slice() {
                    | [person] if is_only_author => person.identifiers.as_slice(),
                    | _ => &[],
                };
                let orcid = known
                    .iter()
                    .filter_map(|identifier| Identifier::new(&identifier.value).normalized())
                    .find(|identifier| identifier.kind == PID::ORCID)
                    .map(|identifier| identifier.value);
                let named = person_from_name(name);
                let parts = stated_person.map(|person| Person {
                    family_names: person.family_names.clone(),
                    given_names: person.given_names.clone(),
                    name_particle: person.name_particle.clone(),
                    name_suffix: person.name_suffix.clone(),
                    ..named.clone()
                });
                Agent::Person(Person {
                    orcid,
                    ..parts.unwrap_or(named)
                })
            }
        }
    }
    /// Citation files that the evidence holds, as they were read.
    fn stated_citations(&self) -> Vec<Cff> {
        self.provenance
            .iter()
            .filter(|evidence| evidence.get("provider").and_then(Value::as_str) == Some("cff"))
            .filter_map(|evidence| evidence.get("metadata").cloned())
            .filter_map(|metadata| serde_json::from_value(metadata).ok())
            .collect()
    }
    /// License and license address of the one citation file that states the first of the rights.
    ///
    /// The licenses are left out when any of them is not an SPDX ID, because the others would then not be the whole statement.
    fn stated_license(
        &self,
        typed: &Map<String, Value>,
        sources: &[Cff],
        read_catalog: impl FnOnce() -> LicenseCatalog,
    ) -> (Option<OneOrMany<String>>, Option<String>) {
        let first = typed_entries::<StructuredRights>(typed, MetadataField::Rights).into_iter().next();
        let source = first.and_then(|first| {
            sources.iter().find(|cff| match (&first.rights_identifier, &first.rights_uri) {
                | (Some(identifier), _) => cff.licenses().any(|license| license.eq_ignore_ascii_case(identifier)),
                | (None, Some(address)) => cff.license_url.as_deref().map(str::trim) == Some(address),
                | (None, None) => false,
            })
        });
        let licenses = source
            .into_iter()
            .flat_map(Cff::licenses)
            .map(str::to_string)
            .unique()
            .collect::<Vec<_>>();
        let known = (!licenses.is_empty()).then(read_catalog);
        let is_known = known.is_some_and(|catalog| licenses.iter().all(|license| catalog.names(license)));
        let license = match licenses.as_slice() {
            | [license] if is_known => Some(OneOrMany::One(license.clone())),
            | _ if is_known => Some(OneOrMany::Many(licenses)),
            | _ => None,
        };
        let address = source.and_then(|cff| cff.license_url.as_deref()).map(str::trim);
        let is_address = |address: &&str| address.validate_url() && Location::from(*address).is_http_or_https();
        (license, address.filter(is_address).map(str::to_string))
    }
    fn label(&self) -> String {
        self.title
            .clone()
            .or_else(|| self.identifiers.first().map(|identifier| identifier.value.clone()))
            .unwrap_or_else(|| "Unidentified candidate".to_string())
    }
}
impl From<Cff> for ArtifactCandidate {
    fn from(cff: Cff) -> Self {
        let structured = StructuredMetadata::from(&cff);
        let provenance = Provenance::Cff {
            metadata: Box::new(cff.clone()),
        };
        let identifiers = cff
            .doi
            .as_deref()
            .map(|doi| Identifier::new(doi).normalized())
            .into_iter()
            .flatten()
            .chain(cff.url.as_deref().map(|url| Identifier::new(url).normalized()).into_iter().flatten())
            .chain(
                cff.identifiers
                    .iter()
                    .flatten()
                    .filter_map(|identifier| Identifier::new(&identifier.value).normalized()),
            )
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let canonical_url = cff
            .url
            .clone()
            .or(cff.repository_code.clone())
            .or(cff.repository.clone())
            .or(cff.repository_artifact.clone());
        let website_pairs = [
            ("Landing page", cff.url.clone()),
            ("Source repository", cff.repository_code.clone()),
            ("Repository", cff.repository.clone()),
            ("Artifact repository", cff.repository_artifact.clone()),
        ];
        let websites = website_pairs
            .into_iter()
            .filter_map(|(description, url)| {
                url.map(|url| Candidate::Website {
                    description: description.to_string(),
                    url,
                })
            })
            .unique_by(|candidate| candidate.url().unwrap_or_default().to_string())
            .collect();
        Self {
            identifiers,
            canonical_url,
            title: Some(cff.title),
            description: cff.abstract_text,
            authors: cff
                .authors
                .into_iter()
                .map(|author| match author {
                    | Agent::Entity(entity) => entity.name.trim().to_string(),
                    | Agent::Person(person) => person_name(&person),
                })
                .filter(|author| !author.is_empty())
                .collect(),
            provider_ids: Vec::new(),
            provenance: vec![serde_json::to_value(provenance).unwrap_or_default()],
            websites,
            keywords: VocabularyKind::Keywords.resolve(cff.keywords.unwrap_or_default(), VocabularyFuzzyMode::Strict),
            sponsors: Vec::new(),
            partners: Vec::new(),
            related: Vec::new(),
            technology: Vec::new(),
            contact: cff.contact.as_deref().and_then(cff_contact),
            ..Self::default()
        }
        .with_structured(structured)
    }
}
impl Report {
    /// Analyze an authorized `/acorn check` command and publish its work-item outputs.
    pub async fn analyze(options: &Options, actor: &HookActor, command_note_id: u64) -> ApiResult<Self> {
        match options.internal_identifier.as_deref().and_then(|iid| iid.parse::<u64>().ok()) {
            | Some(iid) => match work_item(options).await {
                | Ok(item) => match work_item_notes(options).await {
                    | Ok(notes) => {
                        let authorization = match verified_command_author(&notes, command_note_id, actor) {
                            | Some(author_id) => item.authorize(author_id, options).await,
                            | None => Authorization::Denied {
                                reason: "The command author could not be verified; access is denied safely.".to_string(),
                            },
                        };
                        match authorization {
                            | Authorization::Denied { .. } => {
                                let report = Report {
                                    iid,
                                    creator_id: item.author.identifier,
                                    creator_username: item.author.username,
                                    authorization,
                                    candidates: Vec::new(),
                                };
                                Report::publish(&options.clone().with_body(report.render())).await.map(|_| report)
                            }
                            | Authorization::Creator | Authorization::Maintainer => match current_user(options).await {
                                | Ok(bot) => {
                                    let content = item.content(&notes, command_note_id, bot.identifier);
                                    let candidates = classify_content(&content, options).await;
                                    let report = Report {
                                        iid,
                                        creator_id: item.author.identifier,
                                        creator_username: item.author.username,
                                        authorization,
                                        candidates,
                                    };
                                    match report.publish_citations(options).await {
                                        | Ok(()) => Report::publish(&options.clone().with_body(report.render())).await.map(|_| report),
                                        | Err(why) => Err(why),
                                    }
                                }
                                | Err(why) => Err(why),
                            },
                        }
                    }
                    | Err(why) => Err(why),
                },
                | Err(why) => Err(why),
            },
            | None => Err(eyre!("GitLab work-item IID is required")),
        }
    }
    async fn publish(options: &Options) -> ApiResult<Note> {
        let iid = options
            .internal_identifier()
            .and_then(|value| value.parse::<u64>().map_err(|why| eyre!("GitLab work-item IID is invalid — {why}")));
        match (iid, options.body()) {
            | (Ok(iid), Ok(body)) => match options.effects() {
                | Some(effects) => {
                    let iid = iid.to_string();
                    let effect_key = Effect::content_key(["gitlab", options.identifier().unwrap_or("unknown"), "work-item", &iid, "report"], body);
                    Effect::new(effect_key, "gitlab-note", Some(effects))
                        .work_item_note(options, WORK_ITEM_REPORT_MARKER, body)
                        .await
                }
                | None => upsert_work_item_note(options, WORK_ITEM_REPORT_MARKER, body).await,
            },
            | (Err(why), _) | (_, Err(why)) => Err(why),
        }
    }
    /// Render the idempotent work-item report note.
    pub fn render(&self) -> String {
        let application = APPLICATION.to_ascii_uppercase();
        match &self.authorization {
            | Authorization::Denied { reason } => format!(
                "{WORK_ITEM_REPORT_MARKER}\n## {application} citation intake\n\n**Authorization:** Denied\n\n{reason}\n\nNo repository changes were made."
            ),
            | Authorization::Creator | Authorization::Maintainer => {
                let authorization = match self.authorization {
                    | Authorization::Creator => "work-item creator",
                    | Authorization::Maintainer => "project Maintainer",
                    | Authorization::Denied { .. } => "denied",
                };
                let included = self
                    .candidates
                    .iter()
                    .filter(|candidate| candidate.cff.is_some())
                    .map(|candidate| candidate.artifact.label())
                    .collect::<Vec<_>>();
                let excluded = self
                    .candidates
                    .iter()
                    .filter(|candidate| candidate.cff.is_none())
                    .map(|candidate| {
                        let missing = candidate.missing.join(", ");
                        let enrichment = candidate
                            .enrichment_error
                            .as_deref()
                            .map(|error| format!("; enrichment failed: {error}"))
                            .unwrap_or_default();
                        format!("{} — missing {missing}{enrichment}", candidate.artifact.label())
                    })
                    .collect::<Vec<_>>();
                format!(
                    "{WORK_ITEM_REPORT_MARKER}\n## {application} citation intake\n\n**Authorization:** Accepted ({authorization})  \n**Creator:** `{}` (user {})\n\n### Included candidates{}\n\n### Excluded candidates{}",
                    self.creator_username,
                    self.creator_id,
                    included.to_markdown(),
                    excluded.to_markdown()
                )
            }
        }
    }
    fn citation_change_set(&self, base_revision: String) -> ApiResult<ProcessRepositoryResponse> {
        let creator = sluggify(&self.creator_username, self.creator_id);
        self.candidates
            .iter()
            .filter_map(|candidate| candidate.cff.as_ref().map(|cff| (candidate, cff)))
            .map(|(candidate, cff)| match candidate.artifact.identifiers.first() {
                | Some(identifier) => {
                    let kind = identifier.kind.to_string();
                    let hash = HEXLOWER.encode(digest(&SHA256, identifier.value.as_bytes()).as_ref());
                    let suffix = hash.chars().take(12).collect::<String>();
                    let path = format!("citations/work-items/{}/{creator}-{kind}-{suffix}/CITATION.cff", self.iid);
                    serde_norway::to_string(cff)
                        .map(|content| FileChange {
                            content,
                            kind: FileChangeKind::Create,
                            path,
                        })
                        .map_err(|why| eyre!("Failed to serialize citation candidate — {why}"))
                }
                | None => Err(eyre!("Complete citation candidate is missing its identifier")),
            })
            .collect::<ApiResult<Vec<_>>>()
            .map(|mut files| {
                files.sort_by(|left, right| left.path.cmp(&right.path));
                ProcessRepositoryResponse {
                    base_revision,
                    files,
                    reports: vec![],
                }
            })
    }
    async fn publish_citations(&self, options: &Options) -> ApiResult<()> {
        match self.candidates.iter().any(|candidate| candidate.cff.is_some()) {
            | false => Ok(()),
            | true => match project_details(options).await {
                | Ok(project) => match project.default_branch {
                    | Some(target_branch) => match options.branch_head(&target_branch).await {
                        | Ok(base_revision) => match self.citation_change_set(base_revision) {
                            | Ok(changes) if changes.files.is_empty() => Ok(()),
                            | Ok(changes) => {
                                let workflow = format!("citation-work-item-{}", self.iid);
                                let branch = format!("{APPLICATION}/{workflow}");
                                let publication_options = options.clone().with_branch(branch).with_workflow(workflow);
                                match publication_options.effects() {
                                    | Some(effects) => changes
                                        .publish_reconciled(&target_branch, &publication_options, effects)
                                        .await
                                        .map(|_| ()),
                                    | None => changes.publish(&target_branch, &publication_options).await.map(|_| ()),
                                }
                            }
                            | Err(why) => Err(why),
                        },
                        | Err(why) => Err(why),
                    },
                    | None => Err(eyre!("GitLab project has no default branch")),
                },
                | Err(why) => Err(why),
            },
        }
    }
}
impl From<&Cff> for StructuredMetadata {
    /// Read the assertions that have a typed field. Affiliation names have none.
    fn from(cff: &Cff) -> Self {
        let release_date = cff.date_released.as_deref().and_then(StringConversion::to_complete_date);
        let released = release_date.map(|date| {
            TypedActivityDate::init()
                .date_type(ActivityDateType::Issued)
                .date(format!("{date}T00:00:00Z"))
                .build()
        });
        let people = cff.authors.iter().filter_map(|author| match author {
            | Agent::Person(person) => {
                let name = person_name(person);
                let orcid = person.orcid.clone().map(|value| Identifier { kind: PID::ORCID, value });
                let identifiers = orcid
                    .and_then(|identifier| identifier.normalized())
                    .map(|identifier| AgentIdentifier::init().value(identifier.value).scheme("ORCID").build())
                    .into_iter()
                    .collect();
                (!name.is_empty()).then(|| ActivityContributor::init().name(name).identifiers(identifiers).build())
            }
            | Agent::Entity(_) => None,
        });
        let entities = cff.authors.iter().filter_map(|author| match author {
            | Agent::Entity(entity) => Some(entity.name.trim()).filter(|name| !name.is_empty()),
            | Agent::Person(_) => None,
        });
        let organizations = entities.map(|name| ActivityOrganization::from(name.to_string()));
        let licenses = cff.licenses().map(|license| {
            StructuredRights::init()
                .rights_identifier(license)
                .rights_identifier_scheme("SPDX")
                .build()
        });
        let license_url = cff
            .license_url
            .as_deref()
            .map(|url| StructuredRights::init().rights_uri(url.trim()).build());
        Self::default()
            .with(MetadataField::Contributors, people)
            .with(MetadataField::Organizations, organizations)
            .with(MetadataField::Rights, licenses.chain(license_url))
            .with(MetadataField::TypedDates, released)
    }
}
impl WorkItem {
    async fn authorize(&self, author_id: u64, options: &Options) -> Authorization {
        if author_id == self.author.identifier {
            Authorization::Creator
        } else {
            match project_member(options, author_id).await {
                | Ok(member) if member.identifier == author_id && member.access_level >= MAINTAINER_ACCESS_LEVEL => Authorization::Maintainer,
                | Ok(_) => Authorization::Denied {
                    reason: "Only the work-item creator or a project Maintainer can run `/acorn check`.".to_string(),
                },
                | Err(_) => Authorization::Denied {
                    reason: "Authorization could not be established; access is denied safely.".to_string(),
                },
            }
        }
    }
    pub(crate) fn content(&self, notes: &[Note], command_note_id: u64, bot_user_id: u64) -> String {
        once(self.title.as_str())
            .chain(once(self.description.as_str()))
            .chain(notes.iter().filter_map(|note| eligible_note(note, command_note_id, bot_user_id)))
            .filter(|content| !content.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}
fn cff_contact(values: &[Agent]) -> Option<Candidate> {
    values
        .iter()
        .map(|agent| match agent {
            | Agent::Entity(entity) => Candidate::Contact {
                identifier: entity
                    .orcid
                    .as_deref()
                    .and_then(|value| Identifier::new(value).normalized())
                    .filter(|identifier| identifier.kind == PID::ORCID)
                    .map(|identifier| identifier.value),
                email: entity.email.clone(),
            },
            | Agent::Person(person) => Candidate::Contact {
                identifier: person
                    .orcid
                    .as_deref()
                    .and_then(|value| Identifier::new(value).normalized())
                    .filter(|identifier| identifier.kind == PID::ORCID)
                    .map(|identifier| identifier.value),
                email: person.email.clone(),
            },
        })
        .filter(|candidate| matches!(candidate, Candidate::Contact { identifier, email } if identifier.is_some() || email.is_some()))
        .unique()
        .exactly_one()
        .ok()
}
fn cff_identifier_type(identifier: &Identifier) -> IdentifierType {
    match identifier.kind {
        | PID::URL => IdentifierType::Url,
        | PID::SWHID => IdentifierType::Swh,
        | _ => IdentifierType::Other,
    }
}
pub(crate) async fn classify_content(content: &str, options: &Options) -> Vec<ArtifactReport> {
    let candidates = discover_identifiers(content)
        .into_iter()
        .map(|identifier| ArtifactCandidate {
            identifiers: vec![identifier],
            ..ArtifactCandidate::default()
        })
        .chain(Cff::embedded(content).into_iter().map(ArtifactCandidate::from))
        .collect::<Vec<_>>();
    let enriched = join_all(group_artifacts(candidates).into_iter().map(|candidate| candidate.enrich(options))).await;
    let enrichment_errors = enriched
        .iter()
        .filter_map(|(candidate, error)| error.clone().map(|error| (candidate.identifiers.clone(), error)))
        .collect::<Vec<_>>();
    group_artifacts(enriched.into_iter().map(|(candidate, _)| candidate).collect())
        .into_iter()
        .map(|candidate| {
            let enrichment_error = enrichment_errors
                .iter()
                .find(|(identifiers, _)| identifiers.iter().any(|identifier| candidate.identifiers.contains(identifier)))
                .map(|(_, error)| error.clone());
            candidate.classify(enrichment_error)
        })
        .collect()
}
pub(crate) async fn complete_citation_merge(options: &Options) -> ApiResult<bool> {
    let context = options.merge_request_iid().and_then(|iid| {
        options
            .effects()
            .map(|effects| (iid, effects))
            .ok_or_else(|| eyre!("GitLab effects queue is required"))
    });
    match context {
        | Ok((merge_request_iid, effects)) => {
            let merge_options = options.clone().with_internal_identifier(merge_request_iid.to_string());
            match merge_request(&merge_options).await {
                | Ok(details) => {
                    let source_iid = details
                        .source_branch
                        .strip_prefix(&format!("{APPLICATION}/citation-work-item-"))
                        .and_then(|value| value.parse::<u64>().ok());
                    match source_iid.filter(|iid| details.description.contains(&format!("Workflow: `citation-work-item-{iid}`"))) {
                        | Some(source_iid) => match current_user(options).await {
                            | Ok(bot) if details.author.as_ref().is_some_and(|author| author.identifier == bot.identifier) => {
                                let project = options.identifier().unwrap_or("unknown");
                                let item_options = options.clone().with_internal_identifier(source_iid.to_string());
                                let label = format!("{APPLICATION}::collected");
                                let source_iid = source_iid.to_string();
                                let effect = Effect::new(
                                    ["gitlab", project, "work-item", &source_iid, "label", &label],
                                    "gitlab-label",
                                    Some(effects),
                                );
                                let label = effect.work_item_label(&item_options, &label).await;
                                match label {
                                    | Ok(_) => {
                                        let marker = format!("<!-- {APPLICATION}:citation-collected:{merge_request_iid} -->");
                                        let body = format!(
                                            "{marker}\nCitation metadata was collected in [merge request !{merge_request_iid}]({}).",
                                            details.web_url
                                        );
                                        let merge_request_iid = merge_request_iid.to_string();
                                        Effect::new(
                                            ["gitlab", project, "work-item", &source_iid, "completion", &merge_request_iid],
                                            "gitlab-completion-comment",
                                            Some(effects),
                                        )
                                        .completion_comment(&item_options, &marker, &body)
                                        .await
                                        .map(|_| true)
                                    }
                                    | Err(why) => Err(why),
                                }
                            }
                            | Ok(_) => Ok(false),
                            | Err(why) => Err(why),
                        },
                        | None => Ok(false),
                    }
                }
                | Err(why) => Err(why),
            }
        }
        | Err(why) => Err(why),
    }
}
fn eligible_note(note: &Note, command_note_id: u64, bot_user_id: u64) -> Option<&str> {
    match note {
        | Note::WorkItem {
            identifier,
            body,
            author,
            system,
            confidential,
            internal,
        } => {
            let invalid = author.identifier == bot_user_id || author.bot || *system || *confidential || *internal;
            (*identifier < command_note_id && !invalid && !webhook::check_requested(body)).then_some(body)
        }
        | Note::MergeRequest { .. } => None,
    }
}
fn entity_from_name(name: &str) -> Entity {
    Entity {
        address: None,
        alias: None,
        city: None,
        country: None,
        date_end: None,
        date_start: None,
        email: None,
        fax: None,
        location: None,
        name: name.to_string(),
        orcid: None,
        postal_code: None,
        region: None,
        tel: None,
        website: None,
    }
}
fn person_from_name(name: &str) -> Person {
    let (given_names, family_names) = name.rsplit_once(' ').map_or((None, Some(name.to_string())), |(given, family)| {
        (Some(given.to_string()), Some(family.to_string()))
    });
    Person {
        address: None,
        affiliation: None,
        alias: None,
        city: None,
        country: None,
        email: None,
        family_names,
        fax: None,
        given_names,
        name_particle: None,
        name_suffix: None,
        orcid: None,
        postal_code: None,
        region: None,
        tel: None,
        website: None,
    }
}
/// Name of a person with every part that the citation file states.
fn person_name(person: &Person) -> String {
    [&person.given_names, &person.name_particle, &person.family_names, &person.name_suffix]
        .into_iter()
        .flatten()
        .map(|part| part.trim())
        .filter(|part| !part.is_empty())
        .join(" ")
}
/// Entries of one typed field. An entry that the schema cannot read is left out.
fn typed_entries<T: DeserializeOwned>(fields: &Map<String, Value>, field: MetadataField) -> Vec<T> {
    let entries = fields.get(field.as_ref()).and_then(Value::as_array).into_iter().flatten();
    entries.filter_map(|entry| serde_json::from_value(entry.clone()).ok()).collect()
}
pub(crate) fn verified_command_author(notes: &[Note], command_note_id: u64, actor: &HookActor) -> Option<u64> {
    notes.iter().find_map(|note| match note {
        | Note::WorkItem {
            identifier,
            body,
            author,
            system,
            confidential,
            internal,
        } => {
            let verified = *identifier == command_note_id && author.identifier == actor.user_id;
            let invalid = actor.is_bot || author.bot || *system || *confidential || *internal;
            (verified && !invalid && webhook::check_requested(body)).then_some(author.identifier)
        }
        | Note::MergeRequest { .. } => None,
    })
}
