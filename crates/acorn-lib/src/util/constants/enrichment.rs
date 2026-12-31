//! Contract version, default goals and capability descriptions of enrichment.
use super::env::{CITEAS_API_TOKEN, OPENALEX_API_KEY, ORCID_API_TOKEN, ROR_API_TOKEN};
use crate::io::enrichment::planner::{CapabilityProfile, Cost, EvidenceStrength};
use crate::io::gather::extraction::Field;
use acorn_core::util::SemanticVersion;

/// Text that a research activity needs, used when the caller names no goals.
pub const DEFAULT_GOALS: [Field; 5] = [Field::Title, Field::Mission, Field::Challenge, Field::Approach, Field::Impact];
/// Version of the capability contract that plans and reports follow, which is the ACORN version.
pub const ENRICHMENT_CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Capability that looks citations up at CiteAs.
pub(crate) const CITEAS_CAPABILITY: CapabilityProfile = CapabilityProfile {
    cost: Cost::Requests,
    credential: Some(CITEAS_API_TOKEN),
    inputs: &["meta.outputs", "meta.pid", "meta.related"],
    outputs: &["meta.outputs"],
    strength: EvidenceStrength::Identifier,
    version: FIRST_VERSION,
};
/// Fewest words in an excerpt that can support a paraphrased value.
pub(crate) const MIN_EXCERPT_WORDS: usize = 3;
/// Objects whose fields are compared one by one.
pub(crate) const NESTED_FIELDS: [&str; 3] = ["contact", "meta", "sections"];
/// Capability that looks works up at OpenAlex.
pub(crate) const OPENALEX_CAPABILITY: CapabilityProfile = CapabilityProfile {
    cost: Cost::Requests,
    credential: Some(OPENALEX_API_KEY),
    inputs: &["meta.outputs", "meta.pid", "meta.related"],
    outputs: &["meta.outputs"],
    strength: EvidenceStrength::Identifier,
    version: FIRST_VERSION,
};
/// Capability that looks people up at ORCID.
pub(crate) const ORCID_CAPABILITY: CapabilityProfile = CapabilityProfile {
    cost: Cost::Requests,
    credential: Some(ORCID_API_TOKEN),
    inputs: &["contact.familyName", "contact.identifier", "meta.contributors", "meta.outputs"],
    outputs: &[
        "contact.familyName",
        "contact.givenName",
        "contact.identifier",
        "meta.contributors",
        "meta.outputs",
    ],
    strength: EvidenceStrength::Match,
    version: FIRST_VERSION,
};
/// Capability that looks software up at DOE CODE.
pub(crate) const OSTI_CAPABILITY: CapabilityProfile = CapabilityProfile {
    cost: Cost::Requests,
    credential: None,
    inputs: &["meta.identifier", "meta.pid"],
    outputs: &["meta.contributors", "meta.funders", "meta.pid", "meta.typedDates", "subtitle"],
    strength: EvidenceStrength::Identifier,
    version: FIRST_VERSION,
};
/// Field that records which provider changed what. It is evidence, not a change.
pub(crate) const PROVENANCE_FIELD: &str = "meta.enrichment";
/// Capability that looks organizations up at ROR.
pub(crate) const ROR_CAPABILITY: CapabilityProfile = CapabilityProfile {
    cost: Cost::Requests,
    credential: Some(ROR_API_TOKEN),
    inputs: &["contact.affiliation", "contact.organization"],
    outputs: &["meta.organizations"],
    strength: EvidenceStrength::Match,
    version: FIRST_VERSION,
};
/// Capability that resolves terms against the embedded vocabularies.
pub(crate) const VOCABULARY_CAPABILITY: CapabilityProfile = CapabilityProfile {
    cost: Cost::Local,
    credential: None,
    inputs: &[
        "contact.affiliation",
        "contact.organization",
        "meta.funders",
        "meta.keywords",
        "meta.partners",
        "meta.technology",
    ],
    outputs: &[
        "contact.affiliation",
        "contact.organization",
        "contact.telephone",
        "meta.funders",
        "meta.keywords",
        "meta.partners",
        "meta.technology",
    ],
    strength: EvidenceStrength::Vocabulary,
    version: FIRST_VERSION,
};
const FIRST_VERSION: SemanticVersion = SemanticVersion {
    major: 1,
    minor: 0,
    patch: 0,
};
