//! Local ROR joins for validated Research Activity Data; no registry or map effects.
use crate::research_index::{Project, ResearchIndex};
use crate::session::{many, SuppliedFile, Workspace};
use acorn_schema::pid::{PersistentIdentifier, PersistentIdentifierParse, ROR};
use alloc::collections::{BTreeMap, BTreeSet};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Maximum organizations sent to the map and displayed in its equivalent table.
pub const MARKER_LIMIT: usize = 1000;
/// Longest place text sent to the map, in characters; the map accepts up to 1,000 UTF-16 units and refuses its whole state beyond that.
const PLACE_LIMIT: usize = 500;
/// Maximum campaign sites sent to the map; further sites are reported as skipped.
pub const SITE_LIMIT: usize = 1000;
/// Campaign sites from validated records, and the spatial coverage that could not become one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CampaignSites {
    /// Sites in record path and coverage order, at most [`SITE_LIMIT`].
    pub sites: Vec<Site>,
    /// Coverage identifiers that were not usable `geo:` sites, with the reason.
    pub skipped: Vec<SkippedSite>,
}
/// Geographic coordinates from the ROR dump.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Location {
    /// Country display name.
    pub country: String,
    /// Latitude in degrees.
    pub latitude: f64,
    /// Longitude in degrees.
    pub longitude: f64,
}
/// Pinned, generated location index, loaded only on the map route.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LocationIndex {
    /// ROR release version.
    pub version: String,
    /// Release date.
    pub date: String,
    /// Immutable source DOI.
    pub source: String,
    /// Digest of the complete source JSON dump.
    pub source_sha256: String,
    /// Source license.
    pub license: String,
    /// Canonical ROR URL to display name and locations.
    pub organizations: BTreeMap<String, Organization>,
}
/// Immutable map/table projection; source references remain visible without WebGL.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Marker {
    /// Canonical ROR URL and stable selection key.
    pub id: String,
    /// Name from the pinned local registry, or the unresolved identifier.
    pub name: String,
    /// Number of source references, including repeated roles.
    pub references: usize,
    /// Related relative file paths.
    pub activities: BTreeSet<String>,
    /// Stable identifiers of validated projects associated with this organization.
    pub project_ids: BTreeSet<String>,
    /// First deterministic location, if coordinates are available.
    pub location: Option<Location>,
    /// Whether the ROR was present in the pinned index.
    pub resolved: bool,
}
/// Minimal ROR display record, including locationless organizations.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Organization {
    /// ROR display name.
    pub name: String,
    /// Locations in deterministic country/coordinate order.
    pub locations: Vec<Location>,
}
/// A campaign site: one `geo:` spatial coverage entry of a validated record.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Site {
    /// Stable selection key: `site:` followed by the record path and the coverage position.
    pub id: String,
    /// Relative path of the validated record.
    pub record: String,
    /// Record title.
    pub title: String,
    /// WGS 84 latitude in degrees.
    pub latitude: f64,
    /// WGS 84 longitude in degrees.
    pub longitude: f64,
    /// First place name of the coverage entry, when supplied.
    pub place: Option<String>,
    /// `acorn:` model reference from the record's first `ACORN model` subject, when supplied.
    pub model: Option<String>,
    /// That subject's display text, the catalog label by the site encoding.
    pub aircraft: Option<String>,
}
/// A spatial coverage identifier that did not become a site.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SkippedSite {
    /// Relative path of the validated record.
    pub record: String,
    /// Record title.
    pub title: String,
    /// The coverage identifier as supplied.
    pub coverage: String,
    /// Why it is not shown on the map.
    pub reason: String,
}
impl From<&Workspace> for CampaignSites {
    /// Read `meta.spatial` of every validated record. A plain text entry is an identifier. Entries without one are place
    /// names only and are ignored; identifiers that are not valid `geo:` URIs are skipped with a reason.
    fn from(workspace: &Workspace) -> Self {
        let (sites, skipped) = workspace
            .activities()
            .into_iter()
            .flat_map(|(file, value)| {
                let title = value.get("title").and_then(Value::as_str).unwrap_or(&file.path).to_owned();
                let subject = value
                    .pointer("/meta/subjects")
                    .map(many)
                    .unwrap_or_default()
                    .into_iter()
                    .find(|subject| subject.get("subjectScheme").and_then(Value::as_str) == Some("ACORN model"))
                    .filter(|subject| subject.get("valueUri").and_then(Value::as_str).is_some_and(model_reference));
                let model = subject
                    .and_then(|subject| subject.get("valueUri"))
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let aircraft = subject
                    .and_then(|subject| subject.get("subject"))
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
                    .map(str::to_owned);
                value
                    .pointer("/meta/spatial")
                    .map(many)
                    .unwrap_or_default()
                    .into_iter()
                    .enumerate()
                    .filter_map(|(position, coverage)| coverage.get("id").unwrap_or(coverage).as_str().map(|id| (position, id, coverage)))
                    .map(|(position, id, coverage)| {
                        let place = coverage
                            .get("place")
                            .and_then(Value::as_array)
                            .into_iter()
                            .flatten()
                            .filter_map(|place| place.get("text").and_then(Value::as_str))
                            .map(str::trim)
                            .find(|text| !text.is_empty())
                            .map(str::to_owned);
                        geo_coordinates(id)
                            .map(|(latitude, longitude)| Site {
                                id: format!("site:{}#{position}", file.path),
                                record: file.path.clone(),
                                title: title.clone(),
                                latitude,
                                longitude,
                                place,
                                model: model.clone(),
                                aircraft: aircraft.clone(),
                            })
                            .map_err(|reason| SkippedSite {
                                record: file.path.clone(),
                                title: title.clone(),
                                coverage: id.chars().take(200).collect(),
                                reason: reason.to_owned(),
                            })
                    })
                    .collect::<Vec<_>>()
            })
            .fold((Vec::new(), Vec::new()), |(mut sites, mut skipped), result| {
                match result {
                    | Ok(site) if sites.len() < SITE_LIMIT => sites.push(site),
                    | Ok(site) => skipped.push(site.over_limit()),
                    | Err(site) => skipped.push(site),
                }
                (sites, skipped)
            });
        Self { sites, skipped }
    }
}
impl ResearchIndex {
    /// Join this catalog's validated records, and the added locations, to the local index.
    ///
    /// Equals [`markers_with_identifiers`] for the workspace this catalog was built from, without building the catalog
    /// again.
    pub fn organization_markers(&self, workspace: &Workspace, index: &LocationIndex, identifiers: &BTreeSet<String>) -> Vec<Marker> {
        let projects_by_path = self
            .activities
            .iter()
            .map(|activity| (activity.path.as_str(), activity.project_id.as_str()))
            .collect::<BTreeMap<_, _>>();
        references(workspace, identifiers)
            .into_iter()
            .map(|(id, (count, activities))| {
                let organization = index.organizations.get(&id);
                Marker {
                    name: organization.map(|org| org.name.clone()).unwrap_or_else(|| id.clone()),
                    references: count,
                    project_ids: activities
                        .iter()
                        .filter_map(|path| projects_by_path.get(path.as_str()).copied())
                        .map(str::to_owned)
                        .collect(),
                    activities,
                    location: organization
                        .and_then(|org| {
                            org.locations.iter().find(|location| {
                                location.latitude.is_finite()
                                    && location.longitude.is_finite()
                                    && location.latitude.abs() <= 90.0
                                    && location.longitude.abs() <= 180.0
                            })
                        })
                        .cloned(),
                    resolved: organization.is_some(),
                    id,
                }
            })
            .collect()
    }
}
impl Site {
    /// Report a site beyond [`SITE_LIMIT`] as skipped.
    fn over_limit(self) -> SkippedSite {
        SkippedSite {
            coverage: format!("geo:{},{}", self.latitude, self.longitude),
            reason: format!("More than {SITE_LIMIT} sites; only the first {SITE_LIMIT} are shown"),
            record: self.record,
            title: self.title,
        }
    }
}
/// Canonicalize a syntactically valid ROR identifier without a network lookup.
pub fn canonical_ror(value: &str) -> Option<String> {
    ROR::is_valid(value.trim()).then(|| format!("https://ror.org/{}", ROR::from_string(value.trim()).identifier()))
}
fn collect(value: &Value, field: &str, file: &SuppliedFile, references: &mut BTreeMap<String, (usize, BTreeSet<String>)>) {
    match value {
        | Value::Object(fields) => {
            let typed_ror = fields
                .get("scheme")
                .and_then(Value::as_str)
                .is_some_and(|scheme| scheme.eq_ignore_ascii_case("ror"));
            for (key, value) in fields {
                collect(value, if typed_ror && key == "value" { "ror" } else { key }, file, references);
            }
        }
        | Value::Array(values) => {
            for value in values {
                collect(value, field, file, references);
            }
        }
        | Value::String(text)
            if (field == "ror" || text.starts_with("https://ror.org/") || text.starts_with("http://ror.org/")) && ROR::is_valid(text.trim()) =>
        {
            let id = format!("https://ror.org/{}", ROR::from_string(text.trim()).identifier());
            let entry = references.entry(id).or_default();
            entry.0 = entry.0.saturating_add(1);
            entry.1.insert(file.path.clone());
        }
        | _ => {}
    }
}
/// Parse an RFC 5870 `geo:` URI into WGS 84 latitude and longitude, or say why it cannot be a site.
///
/// An altitude and the `u` uncertainty parameter are accepted and ignored; any other coordinate reference system is not.
fn geo_coordinates(uri: &str) -> Result<(f64, f64), &'static str> {
    let trimmed = uri.trim();
    let scheme = trimmed.get(..4).unwrap_or_default();
    let rest = trimmed.get(4..).unwrap_or_default();
    let (path, parameters) = rest.split_once(';').unwrap_or((rest, ""));
    let crs = parameters
        .split(';')
        .filter_map(|parameter| parameter.split_once('='))
        .find(|(name, _)| name.eq_ignore_ascii_case("crs"))
        .map(|(_, value)| value);
    let numbers = path.split(',').map(geo_number).collect::<Vec<_>>();
    let coordinates = match numbers.as_slice() {
        | [Some(latitude), Some(longitude)] | [Some(latitude), Some(longitude), Some(_)] => Some((*latitude, *longitude)),
        | _ => None,
    };
    let wgs84 = crs.is_none_or(|crs| crs.eq_ignore_ascii_case("wgs84"));
    match coordinates {
        | _ if !scheme.eq_ignore_ascii_case("geo:") => Err("Not a geo: URI"),
        | _ if !wgs84 => Err("Only WGS 84 geo: coordinates are supported"),
        | Some((latitude, longitude)) if latitude.abs() <= 90.0 && longitude.abs() <= 180.0 => Ok((latitude, longitude)),
        | Some(_) => Err("Coordinates are out of range"),
        | None => Err("Malformed geo: coordinates"),
    }
}
/// One RFC 5870 `num`: an optional minus sign, digits, and an optional fraction; no exponent, infinity or NaN.
fn geo_number(text: &str) -> Option<f64> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, "0"));
    let valid = !whole.is_empty() && !fraction.is_empty() && whole.bytes().chain(fraction.bytes()).all(|byte| byte.is_ascii_digit());
    valid.then(|| text.parse::<f64>().ok()).flatten()
}
/// Serialize the bounded Cesium bridge view without repeating activity paths or registry records.
pub fn map_payload(markers: &[Marker], projects: &[Project], sites: &[Site], selected: Option<&str>) -> Value {
    json!({
        "version": 1,
        "projects": projects.iter().map(|project| json!({
            "id": project.id,
            "title": project.title,
            "activity_count": project.paths.len(),
        })).collect::<Vec<_>>(),
        "markers": markers.iter().map(|marker| json!({
            "id": marker.id,
            "name": marker.name,
            "references": marker.references,
            "project_ids": marker.project_ids,
            "location": marker.location,
        })).collect::<Vec<_>>(),
        "sites": sites.iter().map(|site| json!({
            "id": site.id,
            "title": site.title,
            "latitude": site.latitude,
            "longitude": site.longitude,
            "place": site.place.as_ref().map(|place| place.chars().take(PLACE_LIMIT).collect::<String>()),
            "model": site.model,
        })).collect::<Vec<_>>(),
        "selected": selected,
    })
}
/// Join all validated session records to the local index, without resolving identifiers.
pub fn markers(workspace: &Workspace, index: &LocationIndex) -> Vec<Marker> {
    markers_with_identifiers(workspace, index, &BTreeSet::new())
}
/// Include explicitly selected RORs without inventing activity references or changing RAD.
pub fn markers_with_identifiers(workspace: &Workspace, index: &LocationIndex, identifiers: &BTreeSet<String>) -> Vec<Marker> {
    ResearchIndex::from(workspace).organization_markers(workspace, index, identifiers)
}
/// Whether `reference` is a well-formed `acorn:<category>/<name>` model reference; the map checks it against its manifest.
pub(crate) fn model_reference(reference: &str) -> bool {
    let segment = |text: &str| {
        !text.is_empty()
            && text
                .split('-')
                .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit()))
    };
    reference
        .strip_prefix("acorn:")
        .and_then(|id| id.split_once('/'))
        .is_some_and(|(category, name)| segment(category) && segment(name))
}
/// Canonical ROR records needed to resolve the current validated workspace and added locations.
pub fn referenced_identifiers(workspace: &Workspace, identifiers: &BTreeSet<String>) -> BTreeSet<String> {
    references(workspace, identifiers).into_keys().collect()
}
fn references(workspace: &Workspace, identifiers: &BTreeSet<String>) -> BTreeMap<String, (usize, BTreeSet<String>)> {
    let mut references = BTreeMap::new();
    for (file, value) in workspace.activities() {
        collect(value, "", file, &mut references);
    }
    for id in identifiers.iter().filter_map(|id| canonical_ror(id)) {
        references.entry(id).or_default();
    }
    references
}
