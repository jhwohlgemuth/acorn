//! Asserted RADS v1 facts from typed records, before display graph aggregation.
//! Source locations belong to the local evidence index and stay out of RDF.
use super::graph::GraphRecord;
use super::graph_rdf::{escape_literal, opaque_id, RDF_TYPE};
use super::logbook::{LogbookCategory, LogbookEntryOrigin, LogbookEventType, LogbookState};
use super::output::{Contributor, Funding, ResearchOutput};
use super::{ActivityDateType, ControlledSubject, LogbookEntry, TypedIdentifier};
use crate::hardware::Resource;
use crate::pid::{Identifier, PublicationIdentifierType, PID};
use crate::standard::datacite::NameType;
use crate::{ClassificationLevel, OrganizationType, Status};
use acorn_core::prelude::{format, String, ToString, Vec};
use alloc::collections::{BTreeMap, BTreeSet};

const RADS: &str = "https://acorn.ornl.gov/ontology/rads/";
const XSD: &str = "http://www.w3.org/2001/XMLSchema#";
type PidValue = (&'static str, String);
/// RDF objects retain the distinction between terms and authored strings.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Object {
    /// Absolute IRI for an entity or controlled value.
    Iri(String),
    /// Lexical value and XML Schema datatype local name.
    Literal(String, &'static str),
}
/// What an identifier belongs to, which limits the types that its text alone can show.
#[derive(Clone, Copy)]
enum Owner {
    /// Person or organization.
    Agent,
    /// Research output.
    Output,
}
/// One statement, possibly supported by several source fields.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Assertion {
    /// Absolute subject IRI.
    pub subject: String,
    /// Absolute property IRI.
    pub predicate: String,
    /// IRI or typed literal.
    pub object: Object,
}
struct Assignment<'a> {
    involvement: Option<&'static str>,
    role: Option<&'a str>,
    scheme: Option<&'a str>,
    start: Option<&'a str>,
    end: Option<&'a str>,
    contact: Option<bool>,
    leader: Option<bool>,
}
/// Local coordinates in the normalized record. List indexes are zero based.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Evidence<'a> {
    /// Source scope, such as a bucket.
    pub source: &'a str,
    /// Relative path within the source.
    pub path: &'a str,
    /// Field or enclosing entity for generated identifiers.
    pub field: String,
}
struct Node {
    iri: String,
    field: String,
}
/// Source-indexed assertions. No provider requests, inference or record mutation.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Projection<'a> {
    /// All supporting fields for each unique assertion.
    pub facts: BTreeMap<Assertion, BTreeSet<Evidence<'a>>>,
    /// Identifier and role fields that could not be assigned safely.
    pub unresolved: BTreeSet<Evidence<'a>>,
}
struct Writer<'a, 'p> {
    record: GraphRecord<'a>,
    projection: &'p mut Projection<'a>,
}
impl Node {
    fn field(&self, suffix: &str) -> String {
        match (self.field.is_empty(), suffix.is_empty()) {
            | (true, _) => suffix.to_string(),
            | (_, true) => self.field.clone(),
            | _ => format!("{}.{suffix}", self.field),
        }
    }
}
impl Owner {
    fn accepts(self, kind: &PID) -> bool {
        let is_agent = matches!(kind, PID::ISNI | PID::ORCID | PID::ROR);
        match self {
            | Self::Agent => is_agent,
            | Self::Output => !is_agent,
        }
    }
    /// Scheme and normalized value of an identifier, by its declared type or else by its text.
    ///
    /// Text alone must name a type that fits the owner. Otherwise a staff number such as `0306406152` would become an ISBN.
    fn pid(self, value: &str, scheme: Option<&str>, uri: Option<&str>) -> Option<PidValue> {
        if scheme.or(uri).is_some() {
            canonical(&declared(scheme, uri), value)
        } else {
            let recognized = TypedIdentifier::from(value.to_string()).recognize(None);
            recognized
                .filter(|identifier| self.accepts(&identifier.kind))
                .and_then(|identifier| canonical(&identifier.kind, &identifier.value))
        }
    }
}
impl<'a> Projection<'a> {
    /// Project validated records, rejecting duplicate source paths.
    /// Distinct records sharing a PID retain distinct subjects.
    pub fn from_records(records: &[GraphRecord<'a>]) -> Result<Self, String> {
        GraphRecord::ordered(records).map(|records| {
            let mut projection = Self::default();
            for record in records {
                Writer {
                    record,
                    projection: &mut projection,
                }
                .activity();
            }
            projection
        })
    }
    /// Deterministic N-Triples subset of Turtle with opaque, source-scoped IDs.
    pub fn to_turtle(&self) -> String {
        let mut text = String::new();
        for fact in self.facts.keys() {
            let value = match &fact.object {
                | Object::Iri(iri) => format!("<{iri}>"),
                | Object::Literal(value, "string") => format!("\"{}\"", escape_literal(value)),
                | Object::Literal(value, kind) => format!("\"{}\"^^<{XSD}{kind}>", escape_literal(value)),
            };
            text.push_str(&format!("<{}> <{}> {value} .\n", fact.subject, fact.predicate));
        }
        text
    }
}
impl<'a> Writer<'a, '_> {
    fn activity(&mut self) {
        let record = self.record.activity;
        let meta = &record.meta;
        let activity = self.node("ResearchActivity", String::new());
        self.text(&activity, "activity_activityId", &meta.identifier, "meta.identifier");
        self.text(&activity, "activity_title", &record.title, "title");
        let status = match meta.status {
            | Status::Active => "ActiveStatus",
            | Status::Canceled => "CanceledStatus",
            | Status::Completed => "CompletedStatus",
            | Status::Paused => "PausedStatus",
        };
        self.term(&activity, "hasActivityStatus", status, "meta.status");
        if let Some(level) = &meta.classification {
            self.term(&activity, "hasSecurityClassification", classification(level), "meta.classification");
        }
        for (i, language) in meta.languages.iter().flat_map(|v| v.iter()).enumerate() {
            self.text(&activity, "activity_language", &language.id, &format!("meta.languages[{i}].id"));
        }
        for (i, date) in meta.typed_dates.iter().flat_map(|v| v.iter()).enumerate() {
            let property = match date.date_type {
                | ActivityDateType::StartDate => Some("activity_startTime"),
                | ActivityDateType::EndDate => Some("activity_endTime"),
                | _ => None,
            };
            if let Some(property) = property {
                self.literal(&activity, property, &date.date, "dateTime", &format!("meta.typed_dates[{i}].date"));
            }
        }
        if let Some(raid) = &meta.raid {
            self.pid(&activity, "hasActivityPID", "meta.raid", PID::RAID, &raid.id);
        }
        for (i, identifier, _) in meta.identifiers() {
            self.pid(&activity, "hasActivityPID", &format!("meta.pid[{i}]"), identifier.kind, &identifier.value);
        }
        for (i, related) in meta.related.iter().flat_map(|v| v.iter()).enumerate() {
            let identifier = related.identifier.identify(None);
            self.pid(
                &activity,
                "referencesPID",
                &format!("meta.related[{i}].identifier"),
                identifier.kind,
                &identifier.value,
            );
        }
        for (i, output) in meta.outputs.iter().flat_map(|v| v.iter()).enumerate() {
            self.output(&activity, i, output);
        }
        for (i, funding) in meta.funders.iter().flat_map(|v| v.iter()).enumerate() {
            self.funding(&activity, &format!("meta.funders[{i}]"), funding, "hasFunder", "fundedBy");
        }
        for (i, keyword) in meta.distinct_keywords() {
            self.subject(&activity, &format!("meta.keywords[{i}]"), keyword, "hasSubject");
        }
        self.participants(&activity);
        self.context(&activity);
    }
    fn agent(&mut self, class: &str, field: String, name: &str) -> Node {
        let agent = self.node(class, field);
        let (id, label) = match class {
            | "Person" => (Some("person_personId"), "person_displayName"),
            | "Organization" => (Some("organization_organizationId"), "organization_name"),
            | _ => (None, "agent_name"),
        };
        if let Some(id) = id {
            self.text(&agent, id, &agent.iri, "");
        }
        self.text(&agent, label, name, "name");
        agent
    }
    fn context(&mut self, activity: &Node) {
        let record = self.record.activity;
        for (i, resource) in record.meta.requirements().iter().enumerate() {
            let (label, required) = match resource {
                | Resource::ASIC { required, .. } => ("ASIC", required),
                | Resource::CPU { required, .. } => ("CPU", required),
                | Resource::DPU { required, .. } => ("DPU", required),
                | Resource::DSP { required, .. } => ("DSP", required),
                | Resource::FPGA { required, .. } => ("FPGA", required),
                | Resource::GPU { required, .. } => ("GPU", required),
                | Resource::NPU { required, .. } => ("NPU", required),
                | Resource::Neuromorphic { required, .. } => ("Neuromorphic", required),
                | Resource::Sensor { required, .. } => ("Sensor", required),
                | Resource::Quantum(device) => ("Quantum", &device.required),
                | Resource::Other(name) => (name.as_str(), &None),
                | Resource::TPU { required, .. } => ("TPU", required),
            };
            if *required != Some(false) {
                let field = format!("meta.infrastructure.requires[{i}]");
                let node = self.node("ResearchResource", field.clone());
                self.link(activity, "requiresResource", &node, &field);
                self.text(&node, "resource_resourceId", &node.iri, "");
                self.text(&node, "resource_name", label, "");
                self.term(&node, "hasResourceType", "HardwareResourceType", "");
            }
        }
        for (i, env) in record.meta.environments().iter().enumerate() {
            let field = format!("meta.infrastructure.environments[{i}]");
            let node = self.node("ComputeEnvironment", field.clone());
            self.link(activity, "executesIn", &node, &field);
            self.text(&node, "resource_resourceId", &env.identifier, "identifier");
            self.text(&node, "compute_computeEnvironmentId", &env.identifier, "identifier");
            self.text(&node, "resource_name", &env.name, "name");
        }
        if let Some(sections) = &record.sections {
            self.statement(activity, "sections.mission", "MissionStatementKind", &sections.mission);
            self.statement(activity, "sections.challenge", "ChallengeStatementKind", &sections.challenge);
            self.statement(activity, "sections.research.focus", "FocusStatementKind", &sections.research.focus);
            for (i, text) in sections.approach.iter().enumerate() {
                self.statement(activity, &format!("sections.approach[{i}]"), "ApproachStatementKind", text);
            }
            for (i, text) in sections.impact.iter().enumerate() {
                self.statement(activity, &format!("sections.impact[{i}]"), "ImpactStatementKind", text);
            }
        }
        for (i, entry) in record.logbook.iter().flat_map(|log| log.entries.iter()).enumerate() {
            if let LogbookEntry::Activity(event) = entry {
                let field = format!("logbook.entries[{i}]");
                let node = self.node("ResearchEvent", field.clone());
                self.link(activity, "hasEvent", &node, &field);
                self.text(&node, "event_eventId", &event.identifier, "identifier");
                self.text(&node, "event_summary", &event.summary, "summary");
                self.literal(&node, "event_timestamp", &event.timestamp, "dateTime", "timestamp");
                self.literal(&node, "event_archived", &event.archived.to_string(), "boolean", "archived");
                if let Some(level) = &event.classification {
                    self.term(&node, "hasEventClassification", classification(level), "classification");
                }
                let term = match event.category {
                    | LogbookCategory::Administration => "AdministrationEventCategory",
                    | LogbookCategory::Collaboration => "CollaborationEventCategory",
                    | LogbookCategory::Data => "DataEventCategory",
                    | LogbookCategory::Engagement => "EngagementEventCategory",
                    | LogbookCategory::Funding => "FundingEventCategory",
                    | LogbookCategory::Infrastructure => "InfrastructureEventCategory",
                    | LogbookCategory::Method => "MethodEventCategory",
                    | LogbookCategory::Other => "OtherEventCategory",
                    | LogbookCategory::Personnel => "PersonnelEventCategory",
                    | LogbookCategory::Publication => "PublicationEventCategory",
                    | LogbookCategory::Research => "ResearchEventCategory",
                    | LogbookCategory::Software => "SoftwareEventCategory",
                };
                self.term(&node, "hasEventCategory", term, "category");
                let term = match event.origin {
                    | LogbookEntryOrigin::Manual => "ManualEventOrigin",
                    | LogbookEntryOrigin::Discovered => "DiscoveredEventOrigin",
                };
                self.term(&node, "hasEventOrigin", term, "origin");
                if let (LogbookEntryOrigin::Discovered, Some(discovery)) = (event.origin, &event.discovery) {
                    let evidence = self.node("DiscoveryEvidence", node.field("discovery"));
                    let provider = discovery.provider.to_string();
                    let key = opaque_id("discovery", &[&provider, &discovery.source]);
                    self.link(&node, "hasDiscoveryEvidence", &evidence, "discovery");
                    self.text(&evidence, "evidence_provider", &provider, "provider");
                    self.text(&evidence, "evidence_sourceKey", &key, "source");
                    self.literal(&evidence, "evidence_discoveredAt", &discovery.discovered_at, "dateTime", "discovered_at");
                }
                let term = match event.state {
                    | LogbookState::Completed => "CompletedEventState",
                    | LogbookState::InProgress => "InProgressEventState",
                    | LogbookState::Upcoming => "UpcomingEventState",
                };
                self.term(&node, "hasEventState", term, "state");
                if let Some(kind) = event.event_type {
                    let term = match kind {
                        | LogbookEventType::Conference => "ConferenceEventType",
                        | LogbookEventType::Exhibition => "ExhibitionEventType",
                        | LogbookEventType::Meeting => "MeetingEventType",
                        | LogbookEventType::Other => "OtherEventType",
                        | LogbookEventType::Presentation => "PresentationEventType",
                        | LogbookEventType::Tour => "TourEventType",
                        | LogbookEventType::Training => "TrainingEventType",
                        | LogbookEventType::Workshop => "WorkshopEventType",
                    };
                    self.term(&node, "hasEventType", term, "event_type");
                }
            }
        }
    }
    fn credit(&mut self, output: &Node, field: &str, creator: bool, credit: &Contributor) {
        let class = match (&credit.name_type, &credit.orcid, &credit.ror) {
            | (Some(NameType::Personal), _, _) | (None, Some(_), None) => "Person",
            | (Some(NameType::Organizational), _, _) | (None, None, Some(_)) => "Organization",
            | _ => "Agent",
        };
        let agent = self.agent(class, output.field(field), &credit.name);
        let property = match (creator, class) {
            | (false, _) => "outputContributor",
            | (true, "Person") => "outputCreatedByPerson",
            | (true, "Organization") => "outputCreatedByOrganization",
            | _ => "outputCreatedByAgent",
        };
        self.link(output, property, &agent, field);
        for (name, scheme, value, expected) in [
            ("orcid", PID::ORCID, &credit.orcid, "Person"),
            ("ror", PID::ROR, &credit.ror, "Organization"),
        ] {
            if let Some(value) = value {
                if class == expected {
                    self.pid(&agent, "hasAgentPID", name, scheme, value);
                } else {
                    self.projection.unresolved.insert(self.evidence(agent.field(name)));
                }
            }
        }
        if class == "Person" {
            for (i, affiliation) in credit.affiliations.iter().enumerate() {
                let path = format!("affiliations[{i}]");
                let org = self.agent("Organization", agent.field(&path), &affiliation.name);
                self.link(&agent, "affiliatedWith", &org, &path);
                if let Some(ror) = &affiliation.ror {
                    self.pid(&org, "hasAgentPID", "ror", PID::ROR, ror);
                }
            }
        }
    }
    fn emit(&mut self, node: &Node, property: &str, value: Object, field: &str) {
        let predicate = if property == "type" {
            RDF_TYPE.to_string()
        } else {
            format!("{RADS}{property}")
        };
        let fact = Assertion {
            subject: node.iri.clone(),
            predicate,
            object: value,
        };
        let evidence = self.evidence(node.field(field));
        self.projection.facts.entry(fact).or_default().insert(evidence);
    }
    fn evidence(&self, field: String) -> Evidence<'a> {
        Evidence {
            source: self.record.source,
            path: self.record.path,
            field,
        }
    }
    fn funding(&mut self, owner: &Node, field: &str, funding: &Funding, sponsor: &str, property: &str) {
        let org = self.agent("Organization", owner.field(field), &funding.name);
        self.link(owner, sponsor, &org, field);
        if let Some(ror) = &funding.ror {
            self.pid(&org, "hasAgentPID", "ror", PID::ROR, ror);
        }
        for (i, award) in funding.awards.iter().enumerate() {
            let path = format!("{field}.awards[{i}]");
            let node = self.node("FundingAward", owner.field(&path));
            self.link(owner, property, &node, &path);
            self.link(&node, "awardedBy", &org, "");
            self.text(&node, "award_awardId", &award.identifier, "identifier");
            if let Some(title) = &award.title {
                self.text(&node, "award_title", title, "title");
            }
            if let Some(doi) = &award.doi {
                self.pid(&node, "hasAwardPID", "doi", PID::DOI, doi);
            }
        }
    }
    fn identifier(&mut self, owner: &Node, property: &str, field: &str, identifier: Option<&PidValue>) {
        if let Some((scheme, value)) = identifier {
            let iri = opaque_id("pid", &[scheme, value]);
            let pid = Node {
                iri,
                field: owner.field(field),
            };
            self.link(owner, property, &pid, field);
            self.term(&pid, "type", "PersistentIdentifier", "");
            self.text(&pid, "pid_scheme", scheme, "");
            self.text(&pid, "pid_value", value, "");
        } else {
            self.projection.unresolved.insert(self.evidence(owner.field(field)));
        }
    }
    fn link(&mut self, parent: &Node, property: &str, child: &Node, field: &str) {
        self.emit(parent, property, Object::Iri(child.iri.clone()), field);
    }
    fn literal(&mut self, node: &Node, property: &str, value: &str, kind: &'static str, field: &str) {
        self.emit(node, property, Object::Literal(value.to_string(), kind), field);
    }
    fn node(&mut self, class: &str, field: String) -> Node {
        let iri = opaque_id("rads", &[self.record.source, self.record.path, class, &field]);
        let node = Node { iri, field };
        self.term(&node, "type", class, "");
        node
    }
    fn output(&mut self, activity: &Node, index: usize, output: &ResearchOutput) {
        let path = format!("meta.outputs[{index}]");
        let node = self.node("ResearchOutput", path.clone());
        self.link(activity, "produces", &node, &path);
        self.text(&node, "output_title", &output.title, "title");
        for (field, property, value) in [
            ("identifier", "output_outputId", &output.identifier),
            ("kind", "output_type", &output.kind),
            ("language", "output_language", &output.language),
            ("version", "output_version", &output.version),
        ] {
            if let Some(value) = value {
                self.text(&node, property, value, field);
            }
        }
        if let Some(year) = output.publication_year {
            self.literal(&node, "output_publicationYear", &year.to_string(), "integer", "publication_year");
        }
        if let Some(doi) = &output.doi {
            self.pid(&node, "hasOutputPID", "doi", PID::DOI, doi);
        }
        for (i, id) in output.alternate_identifiers.iter().flatten().enumerate() {
            let pid = Owner::Output.pid(&id.value, id.scheme.as_deref(), id.scheme_uri.as_deref());
            self.identifier(&node, "hasOutputPID", &format!("alternate_identifiers[{i}]"), pid.as_ref());
        }
        for (name, credits) in [("creators", &output.creators), ("contributors", &output.contributors)] {
            for (i, credit) in credits.iter().flatten().enumerate() {
                self.credit(&node, &format!("{name}[{i}]"), name == "creators", credit);
            }
        }
        for (i, funding) in output.funding.iter().flatten().enumerate() {
            self.funding(&node, &format!("funding[{i}]"), funding, "outputFunder", "outputFunding");
        }
        for (i, subject) in output.subjects.iter().flatten().enumerate() {
            self.subject(&node, &format!("subjects[{i}]"), subject, "outputAssignedSubject");
        }
    }
    fn participants(&mut self, activity: &Node) {
        let meta = &self.record.activity.meta;
        for (i, contributor) in meta.contributors.iter().flat_map(|v| v.iter()).enumerate() {
            let field = format!("meta.contributors[{i}]");
            let ids = contributor
                .identifiers
                .iter()
                .map(|id| Owner::Agent.pid(&id.value, id.scheme.as_deref(), id.scheme_uri.as_deref()))
                .collect::<Vec<_>>();
            let person = ids.iter().flatten().any(|(scheme, _)| *scheme == "ORCID");
            let class = if person { "Person" } else { "Agent" };
            let node = self.agent(class, field.clone(), &contributor.name);
            self.link(activity, "hasContributor", &node, &field);
            for (j, id) in ids.iter().enumerate() {
                self.identifier(&node, "hasAgentPID", &format!("identifiers[{j}]"), id.as_ref());
            }
            for (j, role) in contributor.roles.iter().enumerate() {
                let target = &role.agent;
                let key = Owner::Agent.pid(&target.value, target.scheme.as_deref(), target.scheme_uri.as_deref());
                let matches = key.is_some() && ids.contains(&key);
                let involvement = (person && matches).then_some("involvesPerson");
                let assignment = Assignment {
                    involvement,
                    role: role.role.as_deref(),
                    scheme: role.role_scheme_uri.as_deref(),
                    start: role.start_date.as_deref(),
                    end: role.end_date.as_deref(),
                    contact: role.contact,
                    leader: role.leader,
                };
                self.role(activity, &node, j, assignment);
            }
        }
        for (i, organization) in meta.organizations.iter().flat_map(|v| v.iter()).enumerate() {
            let field = format!("meta.organizations[{i}]");
            let node = self.agent("Organization", field.clone(), &organization.name);
            self.link(activity, "hasOrganization", &node, &field);
            let kind = match organization.organization_type {
                | OrganizationType::Agency => Some("AgencyOrganizationKind"),
                | OrganizationType::Center => Some("CenterOrganizationKind"),
                | OrganizationType::Consortium => Some("ConsortiumOrganizationKind"),
                | OrganizationType::Directorate => Some("DirectorateOrganizationKind"),
                | OrganizationType::Division => Some("DivisionOrganizationKind"),
                | OrganizationType::Facility => Some("FacilityOrganizationKind"),
                | OrganizationType::Ffrdc => Some("FFRDCOrganizationKind"),
                | OrganizationType::Group => Some("GroupOrganizationKind"),
                | OrganizationType::Institute => Some("InstituteOrganizationKind"),
                | OrganizationType::Office => Some("OfficeOrganizationKind"),
                | OrganizationType::Organization => None,
                | OrganizationType::Program => Some("ProgramOrganizationKind"),
            };
            if let Some(kind) = kind {
                self.term(&node, "hasOrganizationKind", kind, "type");
            }
            let ids = organization
                .identifiers
                .iter()
                .map(|id| Owner::Agent.pid(&id.value, id.scheme.as_deref(), id.scheme_uri.as_deref()))
                .collect::<Vec<_>>();
            for (j, id) in ids.iter().enumerate() {
                self.identifier(&node, "hasAgentPID", &format!("identifiers[{j}]"), id.as_ref());
            }
            for (j, role) in organization.roles.iter().enumerate() {
                let target = &role.organization;
                let key = Owner::Agent.pid(&target.value, target.scheme.as_deref(), target.scheme_uri.as_deref());
                let matches = key.is_some() && ids.contains(&key);
                let assignment = Assignment {
                    involvement: matches.then_some("involvesOrganization"),
                    role: role.role.as_deref(),
                    scheme: role.role_scheme_uri.as_deref(),
                    start: role.start_date.as_deref(),
                    end: role.end_date.as_deref(),
                    contact: None,
                    leader: None,
                };
                self.role(activity, &node, j, assignment);
            }
        }
    }
    fn pid(&mut self, owner: &Node, property: &str, field: &str, kind: PID, value: &str) {
        self.identifier(owner, property, field, canonical(&kind, value).as_ref());
    }
    fn role(&mut self, activity: &Node, agent: &Node, index: usize, assignment: Assignment<'_>) {
        let field = agent.field(&format!("roles[{index}]"));
        if let (Some(property), Some(role)) = (assignment.involvement, assignment.role) {
            let node = self.node("Participation", field.clone());
            self.link(activity, "hasParticipation", &node, &field);
            self.link(&node, property, agent, "");
            self.text(&node, "participation_participationId", &node.iri, "");
            let known = [
                "Creator",
                "Contributor",
                "Investigator",
                "Leader",
                "Contact",
                "Maintainer",
                "Reporter",
                "Publisher",
            ];
            let local = known.iter().find(|name| name.eq_ignore_ascii_case(role));
            if let (Some(name), None) = (local, assignment.scheme) {
                self.term(&node, "hasParticipationRole", &format!("{name}Role"), "role");
            } else {
                self.text(&node, "participation_role", role, "role");
            }
            if let Some(uri) = assignment.scheme {
                self.literal(&node, "participation_roleSchemeUri", uri, "anyURI", "role_scheme_uri");
            }
            for (suffix, prop, value) in [
                ("start_date", "participation_startDate", assignment.start),
                ("end_date", "participation_endDate", assignment.end),
            ] {
                if let Some(date) = value {
                    self.literal(&node, prop, date, "dateTime", suffix);
                }
            }
            for (suffix, prop, value) in [
                ("contact", "participation_isContact", assignment.contact),
                ("leader", "participation_isLeader", assignment.leader),
            ] {
                if let Some(flag) = value {
                    self.literal(&node, prop, &flag.to_string(), "boolean", suffix);
                }
            }
        } else {
            self.projection.unresolved.insert(self.evidence(field));
        }
    }
    fn statement(&mut self, activity: &Node, field: &str, kind: &str, text: &str) {
        if !text.trim().is_empty() {
            let node = self.node("ResearchStatement", field.to_string());
            self.link(activity, "hasStatement", &node, field);
            self.text(&node, "statement_statementId", &node.iri, "");
            self.text(&node, "statement_text", text, "");
            self.term(&node, "hasStatementKind", kind, "");
        }
    }
    fn subject(&mut self, owner: &Node, field: &str, subject: &ControlledSubject, property: &str) {
        let node = self.node("Subject", owner.field(field));
        self.link(owner, property, &node, field);
        let id = subject.value_uri.as_deref().unwrap_or(&node.iri);
        self.text(&node, "subject_subjectId", id, "value_uri");
        self.text(&node, "subject_label", &subject.subject, "subject");
        if let Some(uri) = &subject.scheme_uri {
            self.literal(&node, "subject_schemeUri", uri, "anyURI", "scheme_uri");
        }
    }
    fn term(&mut self, node: &Node, property: &str, value: &str, field: &str) {
        self.emit(node, property, Object::Iri(format!("{RADS}{value}")), field);
    }
    fn text(&mut self, node: &Node, property: &str, value: &str, field: &str) {
        self.literal(node, property, value, "string", field);
    }
}
fn canonical(kind: &PID, value: &str) -> Option<PidValue> {
    let scheme = match kind {
        | PID::ARK => Some("ARK"),
        | PID::Arxiv => Some("arXiv"),
        | PID::DOI => Some("DOI"),
        | PID::Handle => Some("Handle"),
        | PID::ISBN => Some("ISBN"),
        | PID::ISNI => Some("ISNI"),
        | PID::ORCID => Some("ORCID"),
        | PID::Patent => Some("Patent"),
        | PID::RAID => Some("RAiD"),
        | PID::ROR => Some("ROR"),
        | PID::RRID => Some("RRID"),
        | PID::SWHID => Some("SWHID"),
        | PID::URN => Some("URN"),
        | PID::PIDINST | PID::Unknown | PID::URL => None,
    };
    let typed = TypedIdentifier::init().value(value.to_string()).scheme(kind.as_ref().to_string()).build();
    scheme.filter(|_| typed.is_valid(&()).is_ok()).and_then(|label| {
        let id = Identifier {
            kind: kind.clone(),
            value: typed.value,
        };
        id.normalized().map(|normalized| {
            let value = if kind == &PID::DOI {
                normalized.value.to_ascii_lowercase()
            } else {
                normalized.value
            };
            (label, value)
        })
    })
}
fn classification(level: &ClassificationLevel) -> &'static str {
    match level {
        | ClassificationLevel::Unclassified => "UnclassifiedClassification",
        | ClassificationLevel::Confidential => "ConfidentialClassification",
        | ClassificationLevel::Secret => "SecretClassification",
        | ClassificationLevel::TopSecret => "TopSecretClassification",
    }
}
fn declared(scheme: Option<&str>, uri: Option<&str>) -> PID {
    let named = scheme.map(PID::from);
    let resolved = uri.and_then(TypedIdentifier::scheme_from_uri);
    match (named, resolved) {
        | (Some(left), Some(right)) if left != right => PID::Unknown,
        | (Some(kind), _) | (None, Some(kind)) => kind,
        | _ => PID::Unknown,
    }
}

#[cfg(test)]
mod tests;
