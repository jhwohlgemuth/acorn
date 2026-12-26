//! Custom `value_parser` functions for clap that map CLI input strings
//! directly to library enum variants, eliminating the need for proxy enums
//! that existed solely to derive `ValueEnum`.
use acorn::io::config::application::Hook;
use acorn::io::gather::extraction::Field;
use acorn::io::ApiResult;
use acorn::io::{Executor, Platform, Remote};
use acorn_acre::AssistantAgent;
use acorn_analysis::readability::ReadabilityType;
use acorn_assistant::contract::ProviderKind;
use acorn_core::{
    time::Day,
    util::{decode_toml_value, MimeType},
};
use acorn_export::deck::{Plugin, Theme};
use acorn_schema::{
    enrichment::Provider,
    standard::{zon, Standard},
    validation::rules,
    OneOrMany, OneOrManyCodec,
};
use color_eyre::eyre::{self, eyre};
use jiff::{tz::TimeZone, SignedDuration, Timestamp};
use serde_json;
use serde_json::Value;
use serde_norway;
use std::path::Path;
use strum::{IntoEnumIterator, VariantNames};

fn current_report_year() -> i16 {
    Timestamp::now().to_zoned(TimeZone::UTC).year()
}
fn expand_report_bound(value: &str, year: i16, upper: bool) -> Result<String, String> {
    match Day::parse(value) {
        | Some(short) => short
            .bounds(year)
            .filter(|(start, _)| rules::date_only(&start.to_string()).is_ok())
            .map(|(start, end)| format!("{}T00:00:00Z", if upper { end } else { start }))
            .ok_or_else(report_bound_error),
        | None => parse_report_bound(value),
    }
}
fn infer_json_lines_standard(path: &Path, content: &str) -> ApiResult<Standard> {
    OneOrMany::<Value>::parse(content, MimeType::JsonLines)
        .map_err(|why| {
            eyre!(
                "Unable to infer source schema for {} — invalid {} ({why})",
                path.display(),
                MimeType::JsonLines
            )
        })
        .and_then(|records| {
            records
                .into_vec()
                .into_iter()
                .enumerate()
                .map(|(index, value)| match value {
                    | Value::Object(map) => Standard::detect_object(&map)
                        .map(|standard| (index, standard))
                        .ok_or_else(|| unknown_standard(path, Some(index), Some(index.saturating_add(1)))),
                    | _ => Err(eyre!(
                        "Unable to infer source schema for {} — record at index {index} (line {}) must be an object",
                        path.display(),
                        index.saturating_add(1)
                    )),
                })
                .collect::<ApiResult<Vec<_>>>()
                .and_then(|standards| match standards.split_first() {
                    | Some(((_, expected), remaining)) => remaining
                        .iter()
                        .find(|(_, actual)| actual != expected)
                        .map_or(Ok(*expected), |(index, actual)| {
                            Err(eyre!(
                                "Unable to infer source schema for {} — mixed standards at record index {index} (line {}): expected {expected}, inferred {actual}",
                                path.display(),
                                index.saturating_add(1)
                            ))
                        }),
                    | None => Err(eyre!("Unable to infer source schema for {} — empty JSON Lines document", path.display())),
                })
        })
}
fn infer_rdf_standard(path: &Path, content: &str, mime: &MimeType) -> ApiResult<Standard> {
    Standard::detect_rdf(content, mime)
        .map_err(|diagnostics| {
            eyre!(
                "Unable to infer source schema for {} — invalid {mime} ({})",
                path.display(),
                diagnostics
                    .into_iter()
                    .map(|diagnostic| diagnostic.to_string())
                    .collect::<Vec<_>>()
                    .join("; ")
            )
        })
        .and_then(|standard| standard.ok_or_else(|| unknown_standard(path, None, None)))
}
/// Infer the metadata standard from JSON, JSON Lines, TOML, YAML, or ZON content.
///
/// Returns `ApiResult<Standard>` — the inferred standard based on
/// the decoded object structure.
pub(crate) fn infer_standard_from_content(path: &Path, content: &str, mime: &MimeType) -> ApiResult<Standard> {
    match mime {
        | MimeType::JsonLines => infer_json_lines_standard(path, content),
        | MimeType::LdJson | MimeType::RdfXml | MimeType::Turtle => infer_rdf_standard(path, content, mime),
        | _ => {
            let root =
                match mime {
                    | mime @ MimeType::Json => serde_json::from_str::<Value>(content)
                        .map_err(|why| eyre!("Unable to infer source schema for {} — invalid {mime} ({why})", path.display())),
                    | mime @ MimeType::Toml => decode_toml_value(content)
                        .map_err(|why| eyre!("Unable to infer source schema for {} — invalid {mime} ({why})", path.display())),
                    | mime @ MimeType::Yaml => serde_norway::from_str::<Value>(content)
                        .map_err(|why| eyre!("Unable to infer source schema for {} — invalid {mime} ({why})", path.display())),
                    | mime @ MimeType::Zon => zon::decode_value(content)
                        .map_err(|why| eyre!("Unable to infer source schema for {} — invalid {mime} ({why})", path.display())),
                    | _ => Err(eyre!("Unable to infer source schema for {} — unsupported file type", path.display())),
                };
            root.and_then(|value| infer_standard_from_value(path, value))
        }
    }
}
fn infer_standard_from_value(path: &Path, root: Value) -> ApiResult<Standard> {
    match root {
        | Value::Object(map) => Standard::detect_object(&map).ok_or_else(|| unknown_standard(path, None, None)),
        | Value::Array(values) => values
            .into_iter()
            .enumerate()
            .map(|(index, value)| match value {
                | Value::Object(map) => Standard::detect_object(&map)
                    .map(|standard| (index, standard))
                    .ok_or_else(|| unknown_standard(path, Some(index), None)),
                | _ => Err(eyre!(
                    "Unable to infer source schema for {} — array item at index {index} must be an object",
                    path.display()
                )),
            })
            .collect::<ApiResult<Vec<_>>>()
            .and_then(|standards| match standards.split_first() {
                | Some(((_, expected), remaining)) => {
                    remaining
                        .iter()
                        .find(|(_, actual)| actual != expected)
                        .map_or(Ok(*expected), |(index, actual)| {
                            Err(eyre!(
                            "Unable to infer source schema for {} — mixed standards at record index {index}: expected {expected}, inferred {actual}",
                            path.display()
                        ))
                        })
                }
                | None => Err(eyre!("Unable to infer source schema for {} — empty array", path.display())),
            }),
        | _ => Err(eyre!(
            "Unable to infer source schema for {} — expected object or array of objects",
            path.display()
        )),
    }
}
/// Parse the name of an agent that can answer for the assistant service.
pub(crate) fn parse_assistant_agent(value: &str) -> Result<AssistantAgent, String> {
    value
        .parse::<AssistantAgent>()
        .map_err(|_| format!("unknown agent '{value}' — expected one of: {}", AssistantAgent::VARIANTS.join(", ")))
}
/// Parse an assistant provider name.
pub(crate) fn parse_assistant_provider(value: &str) -> Result<ProviderKind, String> {
    value
        .parse::<ProviderKind>()
        .map_err(|_| format!("unknown assistant provider '{value}' — expected one of: acp, fixture, openai-compatible"))
}
/// Parse a CLI check-category name into an `acorn_analysis::CheckCategory` variant.
pub(crate) fn parse_check_category(s: &str) -> Result<acorn_analysis::CheckCategory, String> {
    acorn_analysis::CheckCategory::VARIANTS
        .iter()
        .find(|variant| variant.eq_ignore_ascii_case(s))
        .map(|_| acorn_analysis::CheckCategory::from(s))
        .ok_or_else(|| {
            format!(
                "unknown check category '{s}' — expected one of: {}",
                acorn_analysis::CheckCategory::VARIANTS.join(", ")
            )
        })
}
/// Parse a textual check input format.
pub(crate) fn parse_check_format(s: &str) -> Result<MimeType, String> {
    match s.to_lowercase().as_str() {
        | "cff" => Ok(MimeType::Cff),
        | "json" => Ok(MimeType::Json),
        | "jsonc" => Ok(MimeType::Jsonc),
        | "json-ld" | "jsonld" => Ok(MimeType::LdJson),
        | "markdown" | "md" => Ok(MimeType::Markdown),
        | "rdf-xml" | "rdfxml" => Ok(MimeType::RdfXml),
        | "ron" => Ok(MimeType::Ron),
        | "text" | "txt" => Ok(MimeType::Text),
        | "toml" => Ok(MimeType::Toml),
        | "ttl" | "turtle" => Ok(MimeType::Turtle),
        | "yaml" | "yml" => Ok(MimeType::Yaml),
        | "zon" | "zonf" => Ok(MimeType::Zon),
        | _ => Err(format!(
            "unknown check format '{s}' — expected one of: cff, json, jsonc, jsonld, markdown, rdfxml, ron, text, toml, turtle, yaml, zon"
        )),
    }
}
/// Parse a built-in presentation plugin.
pub(crate) fn parse_deck_plugin(value: &str) -> Result<Plugin, String> {
    value.trim().parse::<Plugin>().map_err(|why| why.to_string())
}
/// Parse a presentation theme.
pub(crate) fn parse_deck_theme(value: &str) -> Result<Theme, String> {
    let valid = Theme::iter().map(|theme| theme.to_string()).collect::<Vec<_>>().join(", ");
    Theme::iter()
        .find(|theme| theme.to_string() == value)
        .ok_or_else(|| format!("unknown theme; use one of: {valid}"))
}
/// Parse an enrichment provider name.
pub(crate) fn parse_enrichment_provider(value: &str) -> Result<Provider, String> {
    value.parse::<Provider>().map_err(|why| why.to_string())
}
/// Parse an executable-extension report format.
pub(crate) fn parse_exec_format(value: &str) -> Result<MimeType, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        | "json" => Ok(MimeType::Json),
        | "markdown" | "md" => Ok(MimeType::Markdown),
        | _ => Err("expected `json` or `markdown`".to_string()),
    }
}
/// Parse an executable workflow hook.
pub(crate) fn parse_exec_hook(value: &str) -> Result<Hook, String> {
    value
        .parse::<Hook>()
        .map_err(|_| format!("unknown workflow hook '{value}' — expected one of: check, enrich, format, link, validate"))
}
/// Parse a CLI executor name into an `Executor` variant.
pub(crate) fn parse_executor(s: &str) -> Result<Executor, String> {
    match s.to_lowercase().as_str() {
        | "docker" => Ok(Executor::Docker),
        | "apptainer" => Ok(Executor::Apptainer),
        | "kubernetes" | "k8s" => Ok(Executor::Kubernetes),
        | "podman" => Ok(Executor::Podman),
        | "sandbox" => Ok(Executor::Sandbox),
        | "shell" => Ok(Executor::Shell),
        | "ssh" => Ok(Executor::Ssh),
        | "virtual-machine" | "vm" => Ok(Executor::VirtualMachine),
        | "other" => Ok(Executor::Other("other".to_string())),
        | _ => Err(format!(
            "unknown executor '{s}' — expected one of: \
             docker, apptainer, kubernetes, podman, sandbox, shell, ssh, \
             virtual-machine, other"
        )),
    }
}
/// Parse a research activity field path used by page extraction.
pub(crate) fn parse_gather_field(value: &str) -> Result<Field, String> {
    value.trim().parse::<Field>().map_err(|why| why.to_string())
}
/// Parse an MCP Bundle target platform, including the 64-bit Windows target.
pub(crate) fn parse_mcpb_platform(value: &str) -> Result<Platform, String> {
    match value {
        | "darwin" => Ok(Platform::Darwin),
        | "linux" => Ok(Platform::Linux),
        | "win32" => Ok(Platform::Win32),
        | "win64" => Ok(Platform::Win64),
        | _ => Err(format!("unsupported MCPB platform '{value}'; expected darwin, linux, win32, or win64")),
    }
}
/// Parse a CLI readability metric name into a `ReadabilityType` variant.
pub(crate) fn parse_readability(s: &str) -> Result<ReadabilityType, String> {
    match s.to_lowercase().as_str() {
        | "ari" | "automated readability index" | "automated-readability-index" => Ok(ReadabilityType::ARI),
        | "cli" | "coleman liau index" | "coleman-liau-index" => Ok(ReadabilityType::CLI),
        | "fkgl" | "flesch kincaid grade level" | "flesch-kincaid-grade-level" => Ok(ReadabilityType::FKGL),
        | "fres" | "flesch reading ease" | "flesch-reading-ease" => Ok(ReadabilityType::FRES),
        | "gfi" | "gunning fog index" | "gunning-fog-index" => Ok(ReadabilityType::GFI),
        | "lix" => Ok(ReadabilityType::Lix),
        | "smog" => Ok(ReadabilityType::SMOG),
        | _ => Err(format!(
            "unknown readability metric '{s}' — expected one of: \
             ari, cli, fkgl, fres, gfi, lix, smog"
        )),
    }
}
/// Parse a report bound, retaining short dates for resolution against one UTC year.
pub(crate) fn parse_report_bound(value: &str) -> Result<String, String> {
    match Day::parse(value) {
        | Some(short) => expand_report_bound(value, current_report_year(), false).map(|_| match short {
            | Day::Date { day, month } => format!("{day:02}{month}"),
            | Day::Month(month) => month.to_string(),
        }),
        | None => {
            let timestamp = match rules::date_only(value).is_ok() {
                | true => format!("{value}T00:00:00Z"),
                | false => value.to_string(),
            };
            rules::parse_timestamp(&timestamp).map(|_| timestamp).map_err(|_| report_bound_error())
        }
    }
}
/// Parse an SSH URI used to target a remote Docker daemon.
pub(crate) fn parse_ssh_remote(value: &str) -> Result<Remote, String> {
    value.parse()
}
/// Parse a CLI standard name into an `Standard` variant.
pub(crate) fn parse_standard(s: &str) -> Result<Standard, String> {
    match s.to_lowercase().as_str() {
        | "acre" | "application-configuration-research-enablement" => Ok(Standard::ApplicationConfigurationResearchEnablement),
        | "rad" | "rads" | "research-activity-data" => Ok(Standard::ResearchActivityData),
        | "cff" => Ok(Standard::CitationFileFormat),
        | "ckan" => Ok(Standard::Ckan),
        | "czml" => Ok(Standard::Czml),
        | "datacite" => Ok(Standard::Datacite),
        | "dcat" => Ok(Standard::Dcat),
        | "dcmi" | "dublin-core" => Ok(Standard::DublinCore),
        | "document" | "docx" | "pdf" => Ok(Standard::Document),
        | "huwise" => Ok(Standard::Huwise),
        | "invenio" | "inveniordm" => Ok(Standard::Invenio),
        | "kitfile" => Ok(Standard::Kitfile),
        | "modelkit" => Ok(Standard::ModelKit),
        | "oci" => Ok(Standard::Oci),
        | "raid" => Ok(Standard::Raid),
        | "text" => Ok(Standard::Text),
        | _ => Err(format!(
            "unknown standard '{s}' — expected one of: \
             acre, rad/rads, cff, ckan, czml, datacite, dcat, dcmi, document, huwise, invenio/inveniordm, kitfile, modelkit, oci, raid, text"
        )),
    }
}
/// Parse a positive watch interval.
pub(crate) fn parse_watch_duration(value: &str) -> Result<SignedDuration, String> {
    value.parse::<SignedDuration>().map_err(|why| why.to_string()).and_then(|duration| {
        (duration > SignedDuration::ZERO)
            .then_some(duration)
            .ok_or_else(|| "duration must be greater than zero".to_string())
    })
}
fn report_bound_error() -> String {
    "expected a valid YYYY-MM-DD date, DDMMM or MMM in the current UTC year, or an RFC 3339 timestamp with an explicit UTC offset".to_string()
}
/// Resolve short report bounds using one UTC year and infer a full month when needed.
pub(crate) fn resolve_report_bounds(from: Option<&str>, through: Option<&str>, year: i16) -> Result<(Option<String>, String), String> {
    let through_input = match (through, from) {
        | (None, Some(value)) if matches!(Day::parse(value), Some(Day::Month(_))) => Ok(value),
        | (None, _) => Err("--through is required unless --from is a month abbreviation".to_string()),
        | (Some(value), _) => Ok(value),
    };
    from.map(|value| expand_report_bound(value, year, false))
        .transpose()
        .and_then(|from| through_input.and_then(|value| expand_report_bound(value, year, true).map(|through| (from, through))))
}
fn unknown_standard(path: &Path, index: Option<usize>, line: Option<usize>) -> eyre::Report {
    let location = match (index, line) {
        | (Some(index), Some(line)) => format!("record at index {index} (line {line})"),
        | (Some(index), None) => format!("record at index {index}"),
        | _ => "object".to_string(),
    };
    eyre!(
        "Unable to infer source schema for {} — unrecognized metadata {location}; pass --from explicitly",
        path.display()
    )
}
