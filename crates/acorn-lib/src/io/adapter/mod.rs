//! Schema I/O adapter
//!
//! Hosts std-only path/file behavior for schema types so that [`acorn_schema`]
//! modules stay portable. This module later moves into `acorn-host`.
use self::migrate::Migration;
use crate::{
    error::ApiResult,
    io::{
        database::{
            schema::{ModelRow, Table},
            Database, Operations, Row,
        },
        document::{DocumentFormat, SourceDocument},
        image_paths, jsonc_parse_value,
        oci::{Manifest, OciPlan},
        parent, parse_jsonc_cst, read_file, replace_file, write_file, FromPath, InputOutput, PathConversion,
    },
    util::{constants::app::APPLICATION, StringConversion},
};
use acorn_core::Diagnostic;
use acorn_core::{
    prelude::{vec, Vec},
    util::{decode_toml_value, encode_toml_value, file_extension, LinkedData, MarkdownDecode, MarkdownSupport, MimeType, Unstructured},
};
use acorn_host::{fs::SafePath, terminal::Label};
use acorn_schema::standard::zon;
use acorn_schema::{
    agent::{opencode, Weights},
    codec::DocumentCodec,
    pid::raid::Metadata,
    standard::rads::{Logbook, LogbookEntry, ResearchActivity, ResearchActivityMetadata},
    standard::{
        cff::Cff,
        ckan, czml, datacite, dcat,
        dublin_core::DublinCoreDocument,
        huwise, invenio,
        modelkit::kitfile::{Kitfile, LayerInfo, McpServer},
        text,
        text::Text,
    },
    vocabulary::{VocabularyFormat, VocabularyFuzzyMode},
    ImageObject, MediaObject, OneOrMany, OneOrManyCodec,
};
use color_eyre::eyre::eyre;
use owo_colors::OwoColorize;
use serde::de::DeserializeOwned;
use std::path::{Path, PathBuf};
use tracing::debug;

pub mod migrate;
macro_rules! impl_logbook_input_output {
    ($type:ty, $label:literal) => {
        impl InputOutput for $type {
            fn parse(content: &str) -> Option<Self> {
                serde_json::from_str(content)
                    .ok()
                    .or_else(|| serde_norway::from_str(content).ok())
                    .or_else(|| decode_toml(content).ok())
                    .or_else(|| Self::from_markdown(content).ok())
            }
            fn read(path: impl Into<PathBuf>) -> ApiResult<Self> {
                let source = path.into();
                match MimeType::from_path(&source) {
                    | MimeType::Json | MimeType::Jsonc => Self::read_json(source),
                    | MimeType::Markdown => Self::read_markdown(source),
                    | MimeType::Toml => {
                        read_file(source).and_then(|content| decode_toml(&content).map_err(|why| eyre!("Failed to parse TOML {} — {why}", $label)))
                    }
                    | MimeType::Yaml => Self::read_yaml(source),
                    | _ => Err(eyre!("Unsupported {} file extension", $label)),
                }
            }
            fn read_json(path: PathBuf) -> ApiResult<Self> {
                read_file(path).and_then(|content| serde_json::from_str(&content).map_err(|why| eyre!("Failed to parse JSON {} — {why}", $label)))
            }
            fn read_markdown(path: PathBuf) -> ApiResult<Self> {
                read_file(path).and_then(|content| Self::from_markdown(&content).map_err(|why| eyre!("Failed to parse Markdown {} — {why}", $label)))
            }
            fn read_yaml(path: PathBuf) -> ApiResult<Self> {
                read_file(path).and_then(|content| serde_norway::from_str(&content).map_err(|why| eyre!("Failed to parse YAML {} — {why}", $label)))
            }
            fn serialize_as(&self, mime: &MimeType) -> ApiResult<String> {
                match mime {
                    | MimeType::Json | MimeType::Jsonc => {
                        serde_json::to_string_pretty(self).map_err(|why| eyre!("Failed to serialize JSON {} — {why}", $label))
                    }
                    | MimeType::Markdown => self
                        .to_front_matter()
                        .map(|frontmatter| {
                            let delimiter = MimeType::YAML_FRONTMATTER_DELIMITER;
                            format!("{delimiter}\n{frontmatter}{delimiter}\n{}", self.to_markdown())
                        })
                        .map_err(|why| eyre!("Failed to serialize Markdown {} — {why}", $label)),
                    | MimeType::Toml => serde_json::to_value(self)
                        .map_err(|why| why.to_string())
                        .and_then(|value| encode_toml_value(&value))
                        .map_err(|why| eyre!("Failed to serialize TOML {} — {why}", $label)),
                    | MimeType::Yaml => serde_norway::to_string(self).map_err(|why| eyre!("Failed to serialize YAML {} — {why}", $label)),
                    | _ => Err(eyre!("Unsupported {} serialization mime type: {mime:?}", $label)),
                }
            }
            fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
                let output = path.into();
                match MimeType::from_path(&output) {
                    | MimeType::Json | MimeType::Jsonc => self.write_json(output),
                    | MimeType::Markdown => self.write_markdown(output),
                    | MimeType::Toml => self.serialize_as(&MimeType::Toml).and_then(|content| write_file(output, content)),
                    | MimeType::Yaml => self.write_yaml(output),
                    | _ => Err(eyre!("Unsupported {} file extension for writing", $label)),
                }
            }
            fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
                serde_json::to_string_pretty(self)
                    .map_err(|why| eyre!("Failed to serialize JSON {} — {why}", $label))
                    .and_then(|content| write_file(path.into(), content))
            }
            fn write_markdown(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
                self.serialize_as(&MimeType::Markdown)
                    .and_then(|content| write_file(path.into(), content))
            }
            fn write_yaml(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
                serde_norway::to_string(self)
                    .map_err(|why| eyre!("Failed to serialize YAML {} — {why}", $label))
                    .and_then(|content| write_file(path.into(), content))
            }
        }
    };
}
/// Host-side batch input and output operations for schema types.
pub trait Batch {
    /// Read one or many research activity records from a supported path.
    fn batch_read(_path: impl AsRef<Path>) -> ApiResult<OneOrMany<ResearchActivity>> {
        Err(eyre!("Batch reading is not implemented for this type"))
    }
    /// Write one or many research activity records using the target path format.
    fn batch_write(&self, _path: impl Into<PathBuf>) -> ApiResult<()> {
        Err(eyre!("Batch writing is not implemented for this type"))
    }
}
/// Host-side filesystem operations for authoring Kitfiles.
pub trait KitfileExt {
    /// Resolve the model content declared by a Kitfile against an OCI manifest.
    fn modelkit_content(&self, manifest: &Manifest) -> ApiResult<OciPlan>;
    /// Add or replace the ACORN MCP bundle entry and persist the Kitfile atomically.
    fn update(self, path: impl AsRef<Path>, bundle: impl AsRef<Path>) -> ApiResult<()>;
}
/// Native persistence operations for schema-owned model weights.
pub trait WeightsExt {
    /// Refresh file-level weights for a model while preserving repository-level sources.
    fn persist(self, model_id: &str, database_path: Option<PathBuf>) -> ApiResult<()>;
}
enum Codec {}
impl InputOutput for Cff {
    fn read(path: impl Into<PathBuf>) -> ApiResult<Cff> {
        let source = path.into();
        match MimeType::from(source.display().to_string()) {
            | MimeType::Cff | MimeType::Yaml => Cff::read_yaml(source),
            | MimeType::Json => Cff::read_json(source),
            | _ => Err(eyre!("Unsupported CFF data file extension")),
        }
    }
    fn read_cff(path: impl Into<PathBuf>) -> ApiResult<Cff> {
        Cff::read_yaml(path.into())
    }
    fn read_json(path: PathBuf) -> ApiResult<Cff> {
        Codec::read(MimeType::Json, path)
    }
    fn read_yaml(path: PathBuf) -> ApiResult<Cff> {
        Codec::read(MimeType::Cff, path)
    }
    fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into();
        match MimeType::from(output.display().to_string()) {
            | MimeType::Cff => self.write_cff(output),
            | MimeType::Json => self.write_json(output),
            | MimeType::Yaml => self.write_yaml(output),
            | _ => Err(eyre!("Unsupported CFF data file extension for writing")),
        }
    }
    fn write_cff(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into().with_extension("cff");
        Codec::write(MimeType::Cff, self, output)
    }
    fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into().with_extension("json");
        Codec::write(MimeType::Json, self, output)
    }
    fn write_yaml(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into().with_extension("yaml");
        Codec::write(MimeType::Yaml, self, output)
    }
}
impl Codec {
    fn errors(errors: Vec<Diagnostic>) -> color_eyre::Report {
        eyre!(errors.into_iter().map(|error| error.to_string()).collect::<Vec<_>>().join("\n"))
    }
    fn read<T: DocumentCodec>(format: MimeType, path: PathBuf) -> ApiResult<T> {
        read_file(path).and_then(|content| T::decode(&content, &format).map_err(Self::errors))
    }
    fn write<T: DocumentCodec>(format: MimeType, value: &T, path: PathBuf) -> ApiResult<()> {
        value
            .encode(&format)
            .map_err(|error| eyre!(error.to_string()))
            .and_then(|content| write_file(path, content))
    }
}
impl InputOutput for czml::Document {
    fn parse(content: &str) -> Option<Self> {
        Self::decode(content, &MimeType::Json).ok()
    }
    fn read(path: impl Into<PathBuf>) -> ApiResult<Self> {
        let source = path.into();
        match source.extension().and_then(|extension| extension.to_str()) {
            | Some(extension) if extension.eq_ignore_ascii_case("czml") || extension.eq_ignore_ascii_case("json") => Self::read_json(source),
            | _ => Err(eyre!("Unsupported CZML data file extension")),
        }
    }
    fn read_json(path: PathBuf) -> ApiResult<Self> {
        Codec::read(MimeType::Json, path)
    }
    fn read_yaml(_path: PathBuf) -> ApiResult<Self> {
        Err(eyre!("CZML supports only JSON input"))
    }
    fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into();
        match output.extension().and_then(|extension| extension.to_str()) {
            | Some(extension) if extension.eq_ignore_ascii_case("czml") || extension.eq_ignore_ascii_case("json") => self.write_json(output),
            | _ => Err(eyre!("Unsupported CZML data file extension for writing")),
        }
    }
    fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        Codec::write(MimeType::Json, self, path.into())
    }
    fn write_yaml(&self, _path: impl Into<PathBuf>) -> ApiResult<()> {
        Err(eyre!("CZML supports only JSON output"))
    }
}
impl InputOutput for dcat::Dataset {
    fn read(path: impl Into<PathBuf>) -> ApiResult<dcat::Dataset> {
        let source = path.into();
        match MimeType::from(source.display().to_string()) {
            | MimeType::Json => dcat::Dataset::read_json(source),
            | MimeType::Yaml => dcat::Dataset::read_yaml(source),
            | _ => Err(eyre!("Unsupported DCAT data file extension")),
        }
    }
    fn read_json(path: PathBuf) -> ApiResult<dcat::Dataset> {
        Codec::read(MimeType::Json, path)
    }
    fn read_yaml(path: PathBuf) -> ApiResult<dcat::Dataset> {
        Codec::read(MimeType::Yaml, path)
    }
    fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into();
        match MimeType::from(output.display().to_string()) {
            | MimeType::Json => self.write_json(output),
            | MimeType::Yaml => self.write_yaml(output),
            | _ => Err(eyre!("Unsupported DCAT data file extension for writing")),
        }
    }
    fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into().with_extension("json");
        Codec::write(MimeType::Json, self, output)
    }
    fn write_yaml(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into().with_extension("yaml");
        Codec::write(MimeType::Yaml, self, output)
    }
}
impl InputOutput for DublinCoreDocument {
    fn parse(content: &str) -> Option<Self> {
        [MimeType::Json, MimeType::LdJson, MimeType::Turtle, MimeType::RdfXml, MimeType::Yaml]
            .iter()
            .find_map(|format| Self::decode(content, format).ok())
    }
    fn read(path: impl Into<PathBuf>) -> ApiResult<Self> {
        let source = path.into();
        let format = MimeType::from_path(&source);
        match format {
            | MimeType::Json | MimeType::LdJson | MimeType::RdfXml | MimeType::Turtle | MimeType::Yaml => Codec::read(format, source),
            | _ => Err(eyre!("Unsupported Dublin Core data file extension")),
        }
    }
    fn read_json(path: PathBuf) -> ApiResult<Self> {
        Codec::read(MimeType::Json, path)
    }
    fn read_yaml(path: PathBuf) -> ApiResult<Self> {
        Codec::read(MimeType::Yaml, path)
    }
    fn serialize_as(&self, mime: &MimeType) -> ApiResult<String> {
        self.encode(mime).map_err(|error| eyre!(error.to_string()))
    }
    fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into();
        let format = MimeType::from_path(&output);
        match format {
            | MimeType::Json | MimeType::LdJson | MimeType::RdfXml | MimeType::Turtle | MimeType::Yaml => Codec::write(format, self, output),
            | _ => Err(eyre!("Unsupported Dublin Core data file extension for writing")),
        }
    }
    fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        Codec::write(MimeType::Json, self, path.into().with_extension("json"))
    }
    fn write_yaml(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        Codec::write(MimeType::Yaml, self, path.into().with_extension("yaml"))
    }
}
impl InputOutput for huwise::Dataset {
    fn read(path: impl Into<PathBuf>) -> ApiResult<huwise::Dataset> {
        let source = path.into();
        match MimeType::from(source.display().to_string()) {
            | MimeType::Json => huwise::Dataset::read_json(source),
            | MimeType::Yaml => huwise::Dataset::read_yaml(source),
            | _ => Err(eyre!("Unsupported HuWise data file extension")),
        }
    }
    fn read_json(path: PathBuf) -> ApiResult<huwise::Dataset> {
        Codec::read(MimeType::Json, path)
    }
    fn read_yaml(path: PathBuf) -> ApiResult<huwise::Dataset> {
        Codec::read(MimeType::Yaml, path)
    }
    fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into();
        match MimeType::from(output.display().to_string()) {
            | MimeType::Json => self.write_json(output),
            | MimeType::Yaml => self.write_yaml(output),
            | _ => Err(eyre!("Unsupported HuWise data file extension for writing")),
        }
    }
    fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into().with_extension("json");
        Codec::write(MimeType::Json, self, output)
    }
    fn write_yaml(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into().with_extension("yaml");
        Codec::write(MimeType::Yaml, self, output)
    }
}
impl InputOutput for Kitfile {
    fn parse(content: &str) -> Option<Self> {
        Self::from_yaml(content).ok()
    }
    fn read(path: impl Into<PathBuf>) -> ApiResult<Self> {
        let path = path.into();
        match MimeType::from_path(&path) {
            | MimeType::Json => Self::read_json(path),
            | MimeType::Yaml => Self::read_yaml(path),
            | _ => Err(eyre!("Unsupported Kitfile extension")),
        }
    }
    fn read_json(path: PathBuf) -> ApiResult<Self> {
        read_file(path).and_then(|content| Self::from_resolved_json(content.as_bytes()).map_err(|why| eyre!(why)))
    }
    fn read_yaml(path: PathBuf) -> ApiResult<Self> {
        read_file(path).and_then(|content| Self::from_yaml(&content).map_err(|why| eyre!(why)))
    }
    fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let path = path.into();
        match MimeType::from_path(&path) {
            | MimeType::Json => self.write_json(path),
            | MimeType::Yaml => self.write_yaml(path),
            | _ => Err(eyre!("Unsupported Kitfile extension")),
        }
    }
    fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        self.to_resolved_json()
            .map_err(|why| eyre!(why))
            .and_then(|content| write_file(path, content))
    }
    fn write_yaml(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        self.to_yaml().map_err(|why| eyre!(why)).and_then(|content| write_file(path, content))
    }
}
impl KitfileExt for Kitfile {
    fn modelkit_content(&self, manifest: &Manifest) -> ApiResult<OciPlan> {
        OciPlan::from_kitfile(self, manifest)
    }
    fn update(mut self, path: impl AsRef<Path>, bundle: impl AsRef<Path>) -> ApiResult<()> {
        let path = path.as_ref();
        let directory = path.parent().unwrap_or_else(|| Path::new("."));
        directory
            .canonicalize()
            .map_err(|why| eyre!("Failed to resolve Kitfile directory — {why}"))
            .and_then(|directory| {
                bundle
                    .as_ref()
                    .canonicalize()
                    .map_err(|why| eyre!("Failed to resolve MCPB output — {why}"))
                    .map(|bundle| (directory, bundle))
            })
            .and_then(|(directory, bundle)| {
                SafePath::new(bundle.to_relative(&directory)).map_err(Into::into).and_then(|relative| {
                    let entry = McpServer {
                        name: APPLICATION.to_string(),
                        path: relative.as_path().to_string_lossy().replace('\\', "/"),
                        description: "ACORN Model Context Protocol server".to_string(),
                        layer: LayerInfo::default(),
                    };
                    match self.mcp_servers.iter_mut().find(|candidate| candidate.name == APPLICATION) {
                        | Some(candidate) => *candidate = entry,
                        | None => self.mcp_servers.push(entry),
                    }
                    self.mcp_servers.sort_by(|left, right| left.name.cmp(&right.name));
                    self.to_yaml().map_err(|why| eyre!(why))
                })
            })
            .and_then(|content| replace_file(path, content))
    }
}
impl InputOutput for opencode::Config {
    fn read(path: impl Into<PathBuf>) -> ApiResult<Self> {
        let source = path.into();
        match MimeType::from_path(&source) {
            | MimeType::Json => Self::read_json(source.clone()),
            | MimeType::Jsonc => Self::read_jsonc(source.clone()),
            | _ => Err(eyre!("Unsupported OpenCode configuration file extension")),
        }
    }
    fn read_json(path: PathBuf) -> ApiResult<Self> {
        read_file(path.clone())
            .and_then(|content| serde_json::from_str(&content).map_err(|why| eyre!("Failed to read JSON config `{}` — {}", path.display(), why)))
    }
    fn read_jsonc(path: PathBuf) -> ApiResult<Self> {
        read_file(path.clone()).and_then(|content| {
            parse_jsonc_cst::<Self>(&content)
                .map(|(config, _)| config)
                .map_err(|why| eyre!("Failed to read JSONC config `{}` — {}", path.display(), why))
        })
    }
    fn read_yaml(_path: PathBuf) -> ApiResult<Self> {
        Err(eyre!("YAML format is not supported for OpenCode configuration"))
    }
    fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let target = path.into();
        match MimeType::from_path(&target) {
            | MimeType::Json | MimeType::Jsonc => self.write_json(&target),
            | _ => Err(eyre!("Unsupported OpenCode configuration file extension")),
        }
    }
    fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        serde_json::to_string_pretty(self)
            .map_err(|why| eyre!("Failed to serialize OpenCode config — {why}"))
            .and_then(|content| write_file(path.into(), content))
    }
    fn write_yaml(&self, _path: impl Into<PathBuf>) -> ApiResult<()> {
        Err(eyre!("YAML format is not supported for OpenCode configuration"))
    }
}
impl InputOutput for text::Document {
    fn read(path: impl Into<PathBuf>) -> ApiResult<Self> {
        let source = path.into();
        match DocumentFormat::try_from(&MimeType::from(source.display().to_string())) {
            | Ok(_) => read_document(source),
            | Err(_) => match file_extension(source.display().to_string()).as_deref() {
                | Some("md") | Some("markdown") | Some("txt") | Some("json") | Some("yml") | Some("yaml") => read_document_text(source),
                | _ => Err(eyre!("Unsupported document file extension")),
            },
        }
    }
    fn read_json(path: PathBuf) -> ApiResult<Self> {
        read_document_text(path)
    }
    fn read_markdown(path: PathBuf) -> ApiResult<Self> {
        read_document_text(path)
    }
    fn read_yaml(path: PathBuf) -> ApiResult<Self> {
        read_document_text(path)
    }
    fn serialize_as(&self, mime: &MimeType) -> ApiResult<String> {
        match mime {
            | MimeType::Json | MimeType::Markdown | MimeType::Text | MimeType::Yaml => Ok(self.content.clone()),
            | _ => Err(eyre!("Unsupported document workflow serialization mime type: {mime:?}")),
        }
    }
    fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into();
        match file_extension(output.display().to_string()).as_deref() {
            | Some("md") | Some("markdown") | Some("txt") | Some("json") | Some("yml") | Some("yaml") => write_document_text(self, output),
            | Some("docx") => Err(eyre!("Document writing is not implemented for DOCX")),
            | _ => Err(eyre!("Unsupported document file extension for writing")),
        }
    }
    fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        write_document_text(self, path)
    }
    fn write_markdown(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        write_document_text(self, path)
    }
    fn write_yaml(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        write_document_text(self, path)
    }
}
impl_logbook_input_output!(Logbook, "logbook");
impl_logbook_input_output!(LogbookEntry, "logbook entry");

impl InputOutput for ckan::Package {
    fn parse(content: &str) -> Option<Self> {
        Self::decode(content, &MimeType::Json).ok()
    }
    fn read(path: impl Into<PathBuf>) -> ApiResult<Self> {
        let source = path.into();
        match MimeType::from_path(&source) {
            | MimeType::Json => Self::read_json(source),
            | MimeType::Yaml => Self::read_yaml(source),
            | _ => Err(eyre!("Unsupported CKAN package file extension")),
        }
    }
    fn read_json(path: PathBuf) -> ApiResult<Self> {
        Codec::read(MimeType::Json, path)
    }
    fn read_yaml(path: PathBuf) -> ApiResult<Self> {
        Codec::read(MimeType::Yaml, path)
    }
    fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into();
        match MimeType::from_path(&output) {
            | MimeType::Json => self.write_json(output),
            | MimeType::Yaml => self.write_yaml(output),
            | _ => Err(eyre!("Unsupported CKAN package file extension for writing")),
        }
    }
    fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        Codec::write(MimeType::Json, self, path.into().with_extension("json"))
    }
    fn write_yaml(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        Codec::write(MimeType::Yaml, self, path.into().with_extension("yaml"))
    }
}
impl InputOutput for datacite::Record {
    fn read(path: impl Into<PathBuf>) -> ApiResult<datacite::Record> {
        let source = path.into();
        match MimeType::from(source.display().to_string()) {
            | MimeType::Json => datacite::Record::read_json(source),
            | MimeType::Yaml => datacite::Record::read_yaml(source),
            | _ => Err(eyre!("Unsupported DataCite data file extension")),
        }
    }
    fn read_json(path: PathBuf) -> ApiResult<datacite::Record> {
        Codec::read(MimeType::Json, path)
    }
    fn read_yaml(path: PathBuf) -> ApiResult<datacite::Record> {
        Codec::read(MimeType::Yaml, path)
    }
    fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into();
        match MimeType::from(output.display().to_string()) {
            | MimeType::Json => self.write_json(output),
            | MimeType::Yaml => self.write_yaml(output),
            | _ => Err(eyre!("Unsupported DataCite data file extension for writing")),
        }
    }
    fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into().with_extension("json");
        Codec::write(MimeType::Json, self, output)
    }
    fn write_yaml(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into().with_extension("yaml");
        Codec::write(MimeType::Yaml, self, output)
    }
}
impl InputOutput for invenio::Record {
    fn read(path: impl Into<PathBuf>) -> ApiResult<invenio::Record> {
        let source = path.into();
        match MimeType::from(source.display().to_string()) {
            | MimeType::Json => invenio::Record::read_json(source),
            | MimeType::Yaml => invenio::Record::read_yaml(source),
            | _ => Err(eyre!("Unsupported Invenio data file extension")),
        }
    }
    fn read_json(path: PathBuf) -> ApiResult<invenio::Record> {
        Codec::read(MimeType::Json, path)
    }
    fn read_yaml(path: PathBuf) -> ApiResult<invenio::Record> {
        Codec::read(MimeType::Yaml, path)
    }
    fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into();
        match MimeType::from(output.display().to_string()) {
            | MimeType::Json => self.write_json(output),
            | MimeType::Yaml => self.write_yaml(output),
            | _ => Err(eyre!("Unsupported Invenio data file extension for writing")),
        }
    }
    fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into().with_extension("json");
        Codec::write(MimeType::Json, self, output)
    }
    fn write_yaml(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into().with_extension("yaml");
        Codec::write(MimeType::Yaml, self, output)
    }
}
impl InputOutput for Metadata {
    fn read(path: impl Into<PathBuf>) -> ApiResult<Self> {
        let path = path.into();
        match MimeType::from_path(&path) {
            | MimeType::Json | MimeType::Jsonc => Self::read_json(path),
            | MimeType::Yaml => Self::read_yaml(path),
            | _ => Err(eyre!("Unsupported RAiD metadata file extension")),
        }
    }
    fn read_json(path: PathBuf) -> ApiResult<Self> {
        Codec::read(MimeType::Json, path)
    }
    fn read_yaml(path: PathBuf) -> ApiResult<Self> {
        Codec::read(MimeType::Yaml, path)
    }
    fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        self.write_json(path)
    }
    fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        Codec::write(MimeType::Json, self, path.into())
    }
    fn write_yaml(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        Codec::write(MimeType::Yaml, self, path.into())
    }
}
impl Batch for OneOrMany<ResearchActivity> {
    fn batch_write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into();
        let format = MimeType::from_path(&output);
        // YAML batches use the same JSON-compatible enum mappings as individual RAD records.
        self.encode(if format == MimeType::Yaml { MimeType::Json } else { format.clone() })
            .map_err(|why| eyre!("Serialize research activity data — {why}"))
            .and_then(|content| match format {
                | MimeType::Yaml => serde_norway::from_str::<serde_norway::Value>(&content)
                    .and_then(|value| serde_norway::to_string(&value))
                    .map_err(|why| eyre!("Serialize research activity YAML — {why}")),
                | _ => Ok(content),
            })
            .and_then(|content| write_file(output, content))
    }
}
impl Batch for ResearchActivity {
    fn batch_read(path: impl AsRef<Path>) -> ApiResult<OneOrMany<ResearchActivity>> {
        let source = path.as_ref();
        let mime = MimeType::from_path(source);
        match mime {
            | MimeType::Json | MimeType::JsonLines | MimeType::Yaml | MimeType::Zon => read_file(source)
                .map_err(|why| eyre!("Read research activity data — {why}"))
                .and_then(|content| OneOrMany::parse(&content, mime).map_err(|why| eyre!("Read research activity data — {why}"))),
            | _ => ResearchActivity::read(source)
                .map(OneOrMany::One)
                .map_err(|why| eyre!("Read research activity data — {why}")),
        }
    }
}
impl InputOutput for ResearchActivity {
    fn parse(content: &str) -> Option<Self> {
        [MimeType::Jsonc, MimeType::Yaml, MimeType::Zon, MimeType::Toml]
            .into_iter()
            .find_map(|format| Self::decode(content, &format).ok())
    }
    fn read(path: impl Into<PathBuf>) -> ApiResult<Self> {
        let source = path.into().clone();
        let result = match MimeType::from_path(&source) {
            | MimeType::Json => Self::read_json(source.clone()),
            | MimeType::Jsonc => Self::read_jsonc(source.clone()),
            | MimeType::Markdown => Self::read_markdown(source.clone()),
            | MimeType::Toml => read_research_activity_toml(source.clone()),
            | MimeType::Yaml => Self::read_yaml(source.clone()),
            | MimeType::Zon => Self::read_zon(source.clone()),
            | _ => Err(eyre!("Unsupported research activity data file extension")),
        };
        if let Ok(data) = &result {
            debug!(path = source.to_string_lossy().to_string(), "=> {}", Label::using());
            debug!("=> {} Research activity data = {:#?}", Label::using(), data.dimmed().cyan());
        }
        result
    }
    fn format_with(self, context: Option<PathBuf>) -> Self {
        self.format_with_vocabulary(VocabularyFuzzyMode::Strict, context)
    }
    fn format_with_vocabulary(self, fuzzy: VocabularyFuzzyMode, context: Option<PathBuf>) -> Self {
        <Self as InputOutput>::format_with_vocabulary_report(self, fuzzy, context).value
    }
    fn format_with_vocabulary_report(self, fuzzy: VocabularyFuzzyMode, context: Option<PathBuf>) -> VocabularyFormat<Self> {
        let ResearchActivity { meta, contact, .. } = self.clone();
        let contextualized = ResearchActivity {
            meta: format_metadata(meta, context.clone()),
            contact,
            ..self
        };
        ResearchActivity::format_with_vocabulary_report(contextualized.clone(), fuzzy).unwrap_or(VocabularyFormat {
            reports: Vec::new(),
            value: contextualized,
        })
    }
    fn serialize_as(&self, mime: &MimeType) -> ApiResult<String> {
        self.encode(mime).map_err(|error| eyre!(error.to_string()))
    }
    fn serialize_preserving_front_matter(&self, mime: &MimeType, source: &str) -> ApiResult<String> {
        self.encode_preserving_front_matter(mime, source)
            .map_err(|error| eyre!(error.to_string()))
    }
    fn linked_content(&self) -> ApiResult<Option<String>> {
        serde_json::to_string_pretty(&self.with_context())
            .map(Some)
            .map_err(|why| eyre!("Failed to serialize linked research activity data — {why}"))
    }
    fn read_json(path: PathBuf) -> ApiResult<Self> {
        read_file(path.clone()).and_then(|content| {
            serde_json::from_str::<serde_json::Value>(&content)
                .ok()
                .as_ref()
                .into_iter()
                .for_each(Self::print_migration_warnings);
            Self::decode(&content, &MimeType::Json).map_err(Codec::errors)
        })
    }
    fn read_jsonc(path: PathBuf) -> ApiResult<Self> {
        read_file(path.clone()).and_then(|content| {
            jsonc_parse_value(&content).and_then(|value| {
                Self::print_migration_warnings(&value);
                Self::decode(&content, &MimeType::Jsonc).map_err(Codec::errors)
            })
        })
    }
    fn read_markdown(path: PathBuf) -> ApiResult<Self> {
        Codec::read(MimeType::Markdown, path)
    }
    fn read_yaml(path: PathBuf) -> ApiResult<Self> {
        read_file(path.clone()).and_then(|content| {
            serde_norway::from_str::<serde_json::Value>(&content)
                .ok()
                .as_ref()
                .into_iter()
                .for_each(Self::print_migration_warnings);
            Self::decode(&content, &MimeType::Yaml).map_err(Codec::errors)
        })
    }
    fn read_zon(path: PathBuf) -> ApiResult<Self> {
        read_file(path).and_then(|content| {
            zon::decode_value(&content)
                .map_err(|why| eyre!("Failed to parse ZON RAD — {why}"))
                .and_then(|value| {
                    Self::print_migration_warnings(&value);
                    Self::decode(&content, &MimeType::Zon).map_err(Codec::errors)
                })
        })
    }
    fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into();
        let mime = MimeType::from_path(&output);
        match mime {
            | MimeType::Cff => self.write_cff(output),
            | MimeType::Json | MimeType::Jsonc => self.write_json(output),
            | MimeType::Markdown => self.write_markdown(output),
            | MimeType::Toml => Codec::write(MimeType::Toml, self, output),
            | MimeType::Yaml => self.write_yaml(output),
            | MimeType::Zon => self.write_zon(output),
            | _ => Err(eyre!("Unsupported research activity data file extension for writing")),
        }
    }
    fn write_cff(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into().with_extension("cff");
        let data: Cff = self.into();
        Codec::write(MimeType::Cff, &data, output)
    }
    fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into();
        Codec::write(MimeType::Json, self, output)
    }
    fn write_markdown(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into().with_extension("md");
        Codec::write(MimeType::Markdown, self, output)
    }
    fn write_yaml(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into().with_extension("yaml");
        Codec::write(MimeType::Yaml, self, output)
    }
    fn write_zon(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        Codec::write(MimeType::Zon, self, path.into())
    }
}
impl InputOutput for Text {
    fn read(path: impl Into<PathBuf>) -> ApiResult<Self> {
        let source = path.into();
        match MimeType::from(source.display().to_string()) {
            | MimeType::Markdown | MimeType::Text => read_text(source),
            | MimeType::Json => Self::read_json(source),
            | MimeType::Yaml => Self::read_yaml(source),
            | _ => Err(eyre!("Unsupported plain text file extension")),
        }
    }
    fn read_json(path: PathBuf) -> ApiResult<Self> {
        read_text(path)
    }
    fn read_markdown(path: PathBuf) -> ApiResult<Self> {
        read_text(path)
    }
    fn read_yaml(path: PathBuf) -> ApiResult<Self> {
        read_text(path)
    }
    fn serialize_as(&self, mime: &MimeType) -> ApiResult<String> {
        match mime {
            | MimeType::Json | MimeType::Markdown | MimeType::Text | MimeType::Yaml => Ok(self.content.clone()),
            | _ => Err(eyre!("Unsupported plain text workflow serialization mime type: {mime:?}")),
        }
    }
    fn write(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        let output = path.into();
        match MimeType::from(output.display().to_string()) {
            | MimeType::Markdown | MimeType::Text => write_text(self, output),
            | MimeType::Json => self.write_json(output),
            | MimeType::Yaml => self.write_yaml(output),
            | _ => Err(eyre!("Unsupported plain text file extension for writing")),
        }
    }
    fn write_json(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        write_text(self, path)
    }
    fn write_markdown(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        write_text(self, path)
    }
    fn write_yaml(&self, path: impl Into<PathBuf>) -> ApiResult<()> {
        write_text(self, path)
    }
}
impl WeightsExt for Weights {
    fn persist(self, model_id: &str, database_path: Option<PathBuf>) -> ApiResult<()> {
        ModelRow::init()
            .model_id(model_id.to_string())
            .build()
            .select(database_path.clone(), |row| row.model_id.as_deref() == Some(model_id))
            .and_then(|lookup| match lookup {
                | Some(row) => {
                    let existing = row
                        .weights
                        .as_deref()
                        .and_then(|value| serde_json::from_str::<Weights>(value).ok())
                        .unwrap_or_default();
                    Weights(
                        existing
                            .0
                            .into_iter()
                            .filter(|weight| !(weight.quantization.is_some() && weight.url.contains("/resolve/")))
                            .chain(self.0)
                            .collect(),
                    )
                    .serialize()
                    .map_err(color_eyre::Report::from)
                    .and_then(|weights| {
                        ModelRow {
                            weights: Some(weights),
                            ..row
                        }
                        .update_weights(database_path)
                        .map(|_| ())
                    })
                }
                | None => self.serialize().map_err(color_eyre::Report::from).and_then(|weights| {
                    Database::<Table>::from_path(database_path)
                        .insert(ModelRow::init().model_id(model_id.to_string()).weights(weights).build())
                        .map(|_| ())
                }),
            })
    }
}
fn decode_toml<T: DeserializeOwned>(content: &str) -> Result<T, String> {
    decode_toml_value(content).and_then(|value| serde_json::from_value(value).map_err(|why| why.to_string()))
}
fn format_metadata(metadata: ResearchActivityMetadata, context: Option<PathBuf>) -> ResearchActivityMetadata {
    let path_parent = match context {
        | Some(path) => parent(path),
        | None => PathBuf::from("."),
    };
    debug!(path = path_parent.to_absolute_path(), "=> {} Parent directory", Label::using());
    let name = match image_paths(&path_parent) {
        | value if !value.is_empty() => value.first().and_then(|v| v.file_name().map(|f| f.to_string_lossy().to_string())),
        | _ => None,
    };
    let media = match name {
        | Some(value) => {
            debug!(value, "=> {} First image", Label::using());
            let first_graphic = match metadata.media.clone() {
                | Some(values) if !values.is_empty() => {
                    let caption = metadata.clone().first_image_caption();
                    let image_data = ImageObject::init().caption(caption.to_string()).content_url(value.clone()).build();
                    MediaObject::Image(image_data)
                }
                | Some(_) | None => {
                    let image_data = ImageObject::init().caption("".to_string()).content_url(value.clone()).build();
                    MediaObject::Image(image_data)
                }
            };
            let rest = match metadata.clone().media {
                | Some(values) if !values.is_empty() => values.into_iter().skip(1).collect::<Vec<_>>(),
                | Some(_) | None => vec![],
            };
            Some([vec![first_graphic], rest].concat().into())
        }
        | None => metadata.media.clone(),
    };
    ResearchActivityMetadata { media, ..metadata }.format()
}
fn read_document(path: impl Into<PathBuf>) -> ApiResult<text::Document> {
    SourceDocument::at(path).extract().map(|content| text::Document { content })
}
fn read_document_text(path: impl Into<PathBuf>) -> ApiResult<text::Document> {
    read_file(path.into()).map(|content| text::Document { content })
}
fn read_research_activity_toml(path: PathBuf) -> ApiResult<ResearchActivity> {
    read_file(path).and_then(|content| {
        decode_toml_value(&content)
            .map_err(|why| eyre!("Failed to parse TOML RAD — {why}"))
            .and_then(|value| {
                ResearchActivity::print_migration_warnings(&value);
                ResearchActivity::decode(&content, &MimeType::Toml).map_err(Codec::errors)
            })
    })
}
fn read_text(path: impl Into<PathBuf>) -> ApiResult<Text> {
    read_file(path.into()).map(|content| Text { content })
}
fn write_document_text(value: &text::Document, path: impl Into<PathBuf>) -> ApiResult<()> {
    write_file(path, value.content().to_string())
}
fn write_text(value: &Text, path: impl Into<PathBuf>) -> ApiResult<()> {
    write_file(path, value.content().to_string())
}

#[cfg(test)]
mod tests;
