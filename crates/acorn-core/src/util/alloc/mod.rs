//! Allocation-backed utilities without host-service ownership
//!
//! This module contains common functions and data structures used to build the ACORN command line interface as well as support open science endeavors.
//!
//! ## Example Uses
//! ### Work with semantic versions
//! ```ignore
//! use acorn_core::util::SemanticVersion;
//!
//! let version = SemanticVersion::from_string("1.2.3");
//! assert_eq!(version.minor, 2);
//!
//! assert_eq!(version.major, 1);
//! ```
//!
pub use self::toml::{decode_toml_value, encode_toml_value, MAX_TOML_BYTES};
#[cfg(feature = "std")]
use super::constants::app::{EXEC_HEADER_PREFIX, MAX_EXEC_BYTES};
use super::constants::{CROCKFORD_BASE32_ALPHABET, LINE_SEPARATOR};
#[cfg(feature = "alloc")]
use super::types::OneOrMany;
use crate::error::{AcornError, AcornResult};
use crate::prelude::alloc::{format, vec, HashMap, HashSet, String, ToString, Vec};
use crate::validation::ValidationError;
use ::alloc::collections::BTreeSet;
use aho_corasick::AhoCorasick;
use bon::Builder;
use core::fmt;
use core::iter::{once, successors};
#[cfg(feature = "std")]
use core::str::from_utf8;
use core::str::FromStr;
use derive_more::Display;
use fancy_regex::{Captures, Regex};
use fluent_uri::UriRef;
use jiff::{fmt::temporal::DateTimeParser, tz::Offset, Timestamp};
use jsonc_parser::parse_to_serde_value;
pub use jsonc_parser::ParseOptions;
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[cfg(feature = "std")]
use std::fs::canonicalize;
#[cfg(feature = "std")]
use std::path::{Path, PathBuf};
use strum::EnumIs;
use urlencoding::encode;

mod toml;
static DATE_TIME_PARSER: DateTimeParser = DateTimeParser::new();
/// Trait for augmenting data with linked data context
pub trait LinkedData {
    /// Add linked data (e.g., JSON-LD) context
    fn with_context(&self) -> Self;
}
/// Decode Markdown data into a typed value.
pub trait MarkdownDecode: Sized {
    /// Parse Markdown content into a value.
    fn from_markdown(content: &str) -> Result<Self, String>;
}
/// Heading used when an item is rendered as one entry of a Markdown list.
pub trait MarkdownLabel {
    /// Heading rendered above each item.
    const LABEL: &'static str;
}
/// Write Markdown data, including YAML or TOML front matter and escaped text
pub trait MarkdownSupport {
    /// Decode an encoded Markdown scalar value.
    fn decode_markdown_text(&self) -> String
    where
        Self: AsRef<str>,
    {
        self.as_ref().replace("&#13;", "\r").replace("&#10;", "\n").replace("&amp;", "&")
    }
    /// Deserialize YAML front matter while preserving nested enum representations.
    fn from_front_matter(value: &str) -> Result<Self, String>
    where
        Self: DeserializeOwned + Sized,
    {
        Self::from_front_matter_as(value, &MimeType::Yaml)
    }
    /// Deserialize front matter in `format` while preserving nested enum representations.
    ///
    /// See [`MimeType::decode_frontmatter`] for the supported formats.
    fn from_front_matter_as(value: &str, format: &MimeType) -> Result<Self, String>
    where
        Self: DeserializeOwned + Sized,
    {
        format
            .decode_frontmatter(value)
            .and_then(|value| serde_json::from_value(value).map_err(|why| why.to_string()))
    }
    /// Normalize a vocabulary value for fuzzy matching.
    fn normalize(&self) -> String
    where
        Self: AsRef<str>,
    {
        self.as_ref()
            .chars()
            .filter(|character| !matches!(character, '-' | '_' | '.' | ','))
            .collect::<String>()
            .replace('&', "and")
            .trim()
            .to_string()
    }
    /// Serialize YAML front matter while preserving nested enum representations.
    fn to_front_matter(&self) -> Result<String, String>
    where
        Self: Serialize,
    {
        self.to_front_matter_as(&MimeType::Yaml)
    }
    /// Serialize front matter in `format` while preserving nested enum representations.
    ///
    /// See [`MimeType::encode_frontmatter`] for the supported formats.
    fn to_front_matter_as(&self, format: &MimeType) -> Result<String, String>
    where
        Self: Serialize,
    {
        serde_json::to_value(self)
            .map_err(|why| why.to_string())
            .and_then(|value| format.encode_frontmatter(&value))
    }
    /// Convert `self` to Markdown format string
    fn to_markdown(&self) -> String;
    /// Encode a scalar value so Markdown structure cannot reinterpret its contents.
    fn to_markdown_text(&self) -> String
    where
        Self: AsRef<str>,
    {
        self.as_ref().replace('&', "&amp;").replace('\r', "&#13;").replace('\n', "&#10;")
    }
}
/// Shared parsing policies for JSON-with-comments options.
pub trait ParseOptionsExt {
    /// Return the strict JSON-with-comments parsing policy shared by ACORN entry points.
    fn strict_jsonc() -> Self;
}
/// Helper trait for searching lists of named elements
pub trait Searchable<T> {
    /// Check if a certain value is present in the list
    /// ### Note
    /// This method will differ greatly on the implementation and type of T
    fn contains(&self, _value: &str) -> bool {
        false
    }
    /// Filter list by ISO or ISO3 and return the first match
    /// ### Note
    /// This method is specific to the `Country` type in the GeoNames API, but is included in the trait for convenience and consistency with `find_by_name`
    fn find_by_iso(&self, _value: impl Into<String>) -> Option<T> {
        None
    }
    /// Filter list by name and return the first match
    fn find_by_name(&self, value: impl Into<String>) -> Option<T>;
}
/// Trait for augmenting and formatting string-like values for display.
pub trait StringConversion {
    /// Return the calendar day that starts a complete date or timestamp, as it is written and without converting its offset.
    ///
    /// ### Example
    /// ```rust
    /// use acorn_core::util::StringConversion;
    ///
    /// assert_eq!("2026-01-15T00:00:00-05:00".as_day(), Some("2026-01-15"));
    /// assert_eq!("2026-01".as_day(), None);
    /// ```
    fn as_day(&self) -> Option<&str> {
        None
    }
    /// Replace each run of whitespace with one space and drop it at both ends.
    ///
    /// ### Example
    /// ```rust
    /// use acorn_core::util::StringConversion;
    ///
    /// assert_eq!("  River\n  Survey ".collapse_whitespace(), "River Survey");
    /// ```
    fn collapse_whitespace(&self) -> String;
    /// Return a file name with its parent folder.
    #[cfg(feature = "std")]
    fn file_name_with_parent(&self) -> String;
    /// Collapse whitespace and convert text to lowercase.
    fn normalized(&self) -> String {
        self.collapse_whitespace().to_ascii_lowercase()
    }
    /// Percent-encode the string for use in a URL component.
    fn percent_encode(&self) -> String;
    /// Convert non-alphanumeric runs to hyphens and lowercase ASCII letters.
    fn sluggify(&self) -> String;
    /// Return an absolute path string.
    #[cfg(feature = "std")]
    fn to_absolute_path(&self) -> String;
    /// Normalize text to lowercase ASCII alphanumeric characters.
    fn to_ascii_alphanumeric(&self) -> String;
    /// Return the value when it is a complete ISO 8601 calendar date.
    fn to_complete_date(&self) -> Option<&str> {
        None
    }
    /// Render a path string using native separators.
    #[cfg(feature = "std")]
    fn to_cross_platform_path(&self) -> String;
    /// Render a path string using forward slashes.
    ///
    /// Archive entry names, URIs, and manifest records are specified with `/` separators, so a
    /// Windows path must be converted before it is written into any of them. This is the inverse
    /// of [`Self::to_cross_platform_path`].
    #[cfg(feature = "std")]
    fn to_portable_path(&self) -> String {
        self.to_cross_platform_path().replace('\\', "/")
    }
    /// Truncate text to a UTF-8 byte boundary no greater than `max_bytes`.
    fn truncate_utf8(&self, max_bytes: usize) -> String;
    /// Extract standalone lowercase words while excluding path and dotted tokens.
    fn words(&self) -> Vec<String> {
        let normalized = self.normalized();
        normalized
            .split_whitespace()
            .filter(|word| !word.contains(['/', '\\']))
            .map(|word| word.trim_matches(|character: char| !character.is_ascii_alphanumeric()))
            .filter(|word| !word.contains('.'))
            .flat_map(|word| word.split(|character: char| !character.is_ascii_alphanumeric()))
            .filter(|word| !word.is_empty())
            .map(str::to_string)
            .collect()
    }
}
/// Add persistent-identifier utilities to string values.
pub trait StringExt {
    /// Uppercase the first letter and leave the rest as it is.
    ///
    /// ### Example
    /// ```rust
    /// use acorn_core::util::StringExt;
    ///
    /// assert_eq!("waiting on ORNL".capitalized(), "Waiting on ORNL");
    /// assert_eq!("".capitalized(), "");
    /// ```
    fn capitalized(&self) -> String
    where
        Self: AsRef<str>,
    {
        let mut letters = self.as_ref().chars();
        letters
            .next()
            .map(|first| first.to_uppercase().chain(letters).collect())
            .unwrap_or_default()
    }
    /// Join lines with `\n` after trimming each one and dropping blank lines and lines that start with `comment`.
    ///
    /// ### Example
    /// ```rust
    /// use acorn_core::util::StringExt;
    ///
    /// assert_eq!("# note\nif (a) {\n    b\n}\n".compact_lines("#"), "if (a) {\nb\n}");
    /// ```
    fn compact_lines(&self, comment: &str) -> String;
    /// Escape text so that an HTML or XML element or quoted attribute shows it as it is.
    ///
    /// Control characters other than line feeds and tabs become `U+FFFD`, because no document can hold them.
    /// ### Example
    /// ```rust
    /// use acorn_core::util::StringExt;
    ///
    /// assert_eq!("<b title=\"A & B\">\0".escape_html(), "&lt;b title=&quot;A &amp; B&quot;&gt;\u{fffd}");
    /// ```
    fn escape_html(&self) -> String
    where
        Self: AsRef<str>,
    {
        let shown = |letter: char| {
            if letter.is_control() && !matches!(letter, '\n' | '\t') {
                '\u{fffd}'
            } else {
                letter
            }
        };
        let text: String = self.as_ref().chars().map(shown).collect();
        quick_xml::escape::escape(text.as_str()).into_owned()
    }
    /// Check whether all characters in a string are numeric.
    fn is_numeric(&self) -> bool;
    /// Whether text between dollar signs starts with an amount of money, as in "$5 to $10", and is not a formula.
    ///
    /// What follows an amount is prose, so it has words or stops at a sign that no formula ends with, as in "$5-$10".
    /// ### Example
    /// ```rust
    /// use acorn_core::util::StringExt;
    ///
    /// assert!("5 to ".is_price() && "1,200.50".is_price());
    /// assert!(!"5x + 1".is_price() && !"E = mc^2".is_price());
    /// ```
    fn is_price(&self) -> bool
    where
        Self: AsRef<str>,
    {
        let text = self.as_ref();
        let digit = |letter: char| letter.is_ascii_digit();
        let amount = text.chars().all(|letter| digit(letter) || matches!(letter, ',' | '.'));
        let ends = |letter: char| letter.is_alphanumeric() || matches!(letter, ')' | ']' | '|' | '!' | '\'');
        let word = |part: &str| part.chars().count() > 1 && part.chars().all(char::is_alphabetic);
        let mut parts = text
            .split_whitespace()
            .map(|part| part.trim_matches(|letter: char| !letter.is_alphanumeric()));
        let prose = parts.any(word) || !text.ends_with(ends);
        text.starts_with(digit) && !text.contains(['\\', '^', '_', '=', '{', '+']) && (amount || prose)
    }
    /// Trim list values and discard empty strings when supported.
    fn trim_and_compact(self) -> Self
    where
        Self: Sized,
    {
        self
    }
}
/// Add enhanced string interpolation functionality
pub trait StringInterpolation<T>
where
    T: AsRef<str> + ToString,
{
    /// Replace placeholder instances with a given value (basic interpolation based on handlebars template syntax)
    fn replace_placeholder_with_string(&self, placeholder: &str, value: &str) -> String;
    /// Prepend indentation while preserving indentation already present on each line
    fn with_additional_indent(&self, spaces: usize) -> String;
    /// Prepend indentation of a given number of spaces to each line of a text
    fn with_indent(&self, spaces: usize) -> String;
}
/// Format data structures as prose suitable for static analysis
pub trait ToProse {
    /// Convert `self` to prose format string
    fn to_prose(&self) -> String;
}
/// Trait for adding chunking functionality
pub trait ToStringChunks<T>
where
    T: AsRef<str> + ToString,
{
    /// Chunk a string into substrings of a given size
    fn chunk(&self, size: usize) -> Vec<String>;
}
/// Expose raw text content from structures with a content field
pub trait Unstructured {
    /// Return raw content as a string slice
    fn content(&self) -> &str;
}
/// Extension methods for JSON values
pub trait ValueExt {
    /// List the dotted paths of leaf values that differ between `self` and `other`.
    ///
    /// A key missing from one object compares as null, so a null and an omitted key are equal.
    /// ### Example
    /// ```rust
    /// use acorn_core::util::ValueExt;
    /// use serde_json::json;
    ///
    /// let before = json!({"bind": {"grpc": null, "rpc": "127.0.0.1:8001"}, "name": "acorn"});
    /// let after = json!({"bind": {"grpc": "127.0.0.1:50051", "rpc": "127.0.0.1:8001"}});
    /// assert_eq!(before.changed_paths(&after), ["bind.grpc", "name"]);
    /// ```
    fn changed_paths(&self, other: &Self) -> Vec<String>;
}
/// Cryptographic hash algorithm used across ACORN metadata and packaging.
///
/// This enum is shared by DCAT checksum metadata and BagIt manifest workflows.
#[derive(Clone, Debug, Default, Display, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub enum ChecksumAlgorithm {
    /// SHA-256 secure hash algorithm (default)
    #[default]
    #[display("sha256")]
    #[serde(rename = "SHA256", alias = "sha256")]
    Sha256,
    /// MD2 message-digest algorithm
    #[display("md2")]
    #[serde(rename = "MD2", alias = "md2")]
    Md2,
    /// MD4 message-digest algorithm
    #[display("md4")]
    #[serde(rename = "MD4", alias = "md4")]
    Md4,
    /// MD5 message-digest algorithm
    #[display("md5")]
    #[serde(rename = "MD5", alias = "md5")]
    Md5,
    /// MD6 message-digest algorithm
    #[display("md6")]
    #[serde(rename = "MD6", alias = "md6")]
    Md6,
    /// SHA-1 secure hash algorithm
    #[display("sha1")]
    #[serde(rename = "SHA1", alias = "sha1")]
    Sha1,
    /// SHA-224 secure hash algorithm
    #[display("sha224")]
    #[serde(rename = "SHA224", alias = "sha224")]
    Sha224,
    /// SHA-384 secure hash algorithm
    #[display("sha384")]
    #[serde(rename = "SHA384", alias = "sha384")]
    Sha384,
    /// SHA-512 secure hash algorithm
    #[display("sha512")]
    #[serde(rename = "SHA512", alias = "sha512")]
    Sha512,
}
/// SPDX compliant license identifier
///
/// See <https://spdx.org/licenses/> for more information
#[derive(Clone, Debug, Display, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub enum License {
    /// GNU Affero General Public License v3.0 only
    #[display("AGPL-3.0-only")]
    #[serde(alias = "AGPL-3.0-only")]
    Agpl3Only,
    /// Apache License 2.0
    #[display("Apache-2.0")]
    #[serde(alias = "Apache-2.0")]
    Apache2,
    /// BSD 3-Clause "New" or "Revised" License
    #[display("BSD-3-Clause")]
    #[serde(alias = "BSD-3-Clause")]
    Bsd3Clause,
    /// Creative Commons Zero v1.0 Universal
    #[display("CC0-1.0")]
    #[serde(alias = "CC0-1.0", alias = "Creative Commons CC-0")]
    CreativeCommons,
    /// GNU General Public License v2.0 only
    #[display("GPL-2.0-only")]
    #[serde(alias = "GPL-2.0-only")]
    Gpl2Only,
    /// GNU General Public License v2.0 with Classpath exception
    #[display("GPL-2.0-with-classpath-exception")]
    #[serde(alias = "GPL-2.0-with-classpath-exception")]
    Gpl2WithClasspathException,
    /// GNU General Public License v3.0 only
    #[display("GPL-3.0-only")]
    #[serde(alias = "GPL-3.0-only")]
    Gpl3Only,
    /// GNU General Public License v3.0 or later
    #[display("GPL-3.0-or-later")]
    #[serde(alias = "GPL-3.0-or-later")]
    Gpl3OrLater,
    /// GNU Lesser General Public License v2.1 only
    #[display("LGPL-2.1-only")]
    #[serde(alias = "LGPL-2.1-only")]
    Lgpl21Only,
    /// LaTeX Project Public License v1.3c
    #[display("LPPL-1.3c")]
    #[serde(alias = "LPPL-1.3c")]
    Lppl13c,
    /// MIT License
    #[display("MIT")]
    #[serde(alias = "MIT")]
    Mit,
    /// PostgreSQL License
    #[display("PostgreSQL")]
    #[serde(alias = "PostgreSQL")]
    PostgreSql,
    /// Custom license reference for proprietary software
    #[display("Proprietary")]
    #[serde(alias = "LicenseRef-Proprietary")]
    Proprietary,
    /// Python Software Foundation License (based on PSF)
    #[display("PSF-based")]
    #[serde(alias = "PSF-based")]
    PsfBased,
    /// Python Software Foundation License 2.0
    #[display("PSF-2.0")]
    #[serde(alias = "PSF-2.0")]
    Psf2,
    /// Public domain (i.e., no license)
    #[display("Public Domain")]
    #[serde(alias = "Public Domain")]
    PublicDomain,
    /// Unknown license
    #[display("Unknown")]
    Unknown,
    /// Various licenses (mixed or unspecified)
    #[display("Various")]
    #[serde(alias = "Various")]
    Various,
    /// World Wide Web Consortium License
    #[display("W3C")]
    #[serde(alias = "W3C")]
    W3C,
}
/// Supports an incomplete list of common <span title="Multipurpose Internet Mail Extension">MIME</span> types
///
/// See listing of [common HTTP MIME types](https://developer.mozilla.org/en-US/docs/Web/HTTP/MIME_types/Common_types) and <https://mimetype.io/all-types> for more information
#[derive(Clone, Debug, Deserialize, Display, EnumIs, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MimeType {
    /// Citation File Format (CFF)
    /// ### Note
    /// > CFF does not have a standard MIME type, but is valid YAML
    ///
    /// See <https://citation-file-format.github.io/> for more information
    #[display("application/yaml")]
    Cff,
    /// Comma Separated Values (CSV)
    #[display("text/csv")]
    Csv,
    /// Binary Microsoft Word document.
    #[display("application/msword")]
    Doc,
    /// OOXML Microsoft Word document.
    #[display("application/vnd.openxmlformats-officedocument.wordprocessingml.document")]
    Docx,
    /// EPUB publication.
    #[display("application/epub+zip")]
    Epub,
    /// Microsoft Excel workbook.
    #[display("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")]
    Excel,
    /// GPT-Generated Unified Format (GGUF) model
    ///
    /// See <https://github.com/ggml-org/ggml/blob/master/docs/gguf.md> for more information
    #[display("application/vnd.gguf.model")]
    Gguf,
    /// Gzip-compressed data.
    #[display("application/gzip")]
    Gzip,
    /// HyperText Markup Language (HTML)
    ///
    /// See <https://html.spec.whatwg.org/>
    #[display("text/html")]
    #[serde(alias = "htm")]
    Html,
    /// Linked Data [JSON](https://www.json.org/json-en.html)
    ///
    /// See <https://json-ld.org/>
    #[display("application/ld+json")]
    #[serde(alias = "jsonld", alias = "json-ld")]
    LdJson,
    /// Joint Photographic Experts Group (JPEG)
    #[display("image/jpeg")]
    Jpeg,
    /// JavaScript Object Notation (JSON)
    ///
    /// See <https://www.json.org/json-en.html>
    #[display("application/json")]
    Json,
    /// JSON with Comments (JSONC)
    ///
    /// See <https://code.visualstudio.com/docs/languages/json#_json-with-comments>
    #[display("application/jsonc")]
    Jsonc,
    /// Newline-delimited JSON records.
    ///
    /// See <https://github.com/ndjson/ndjson-spec>
    #[display("application/x-ndjson")]
    #[serde(alias = "jsonl")]
    JsonLines,
    /// Markdown
    #[display("text/markdown")]
    #[serde(alias = "md")]
    Markdown,
    /// Model card
    #[display("application/vnd.ai.modelcard.v1+json")]
    ModelCard,
    /// ONNX (Open Neural Network Exchange) model
    ///
    /// See <https://onnx.ai/> for more information
    #[display("application/vnd.onnx.model")]
    Onnx,
    /// OCI layer media type accepted for model artifacts.
    #[display("{_0}")]
    OciLayer(String),
    /// OpenDocument presentation.
    #[display("application/vnd.oasis.opendocument.presentation")]
    Odp,
    /// OpenDocument spreadsheet.
    #[display("application/vnd.oasis.opendocument.spreadsheet")]
    Ods,
    /// OpenDocument text.
    #[display("application/vnd.oasis.opendocument.text")]
    Odt,
    /// OpenType Font (OTF)
    #[display("font/otf")]
    Otf,
    /// Parquet format
    ///
    /// See <https://parquet.apache.org> for more information
    #[display("application/x-parquet")]
    Parquet,
    /// Portable Document Format (PDF)
    #[display("application/pdf")]
    Pdf,
    /// Pikchr diagram source.
    ///
    /// See <https://pikchr.org/>. `text/x-pikchr` is an ACORN convention, not a registered media type.
    #[display("text/x-pikchr")]
    Pikchr,
    /// Portable Network Graphic (PNG)
    #[display("image/png")]
    Png,
    /// Binary Microsoft PowerPoint presentation.
    #[display("application/vnd.ms-powerpoint")]
    Ppt,
    /// PyTorch model
    ///
    /// Commonly used for `.pt` and `.pth` model files.
    #[display("application/vnd.pytorch.model")]
    Pytorch,
    /// PowerPoint Presentation (modern format)
    ///
    /// See <https://en.wikipedia.org/wiki/Office_Open_XML>
    #[display("application/vnd.openxmlformats-officedocument.presentationml.presentation")]
    #[serde(alias = "pptx")]
    Powerpoint,
    /// LLM Prompt template
    ///
    /// This includes .prompt files (see <https://google.github.io/dotprompt/>)
    #[display("application/vnd.ai.prompt.v1+json")]
    Prompt,
    /// Resource Description Framework XML syntax.
    #[display("application/rdf+xml")]
    #[serde(alias = "rdf")]
    RdfXml,
    /// Rich Text Format.
    #[display("application/rtf")]
    Rtf,
    /// Rhai script.
    #[display("text/x-rhai")]
    Rhai,
    /// Rusty Object Notation (RON).
    ///
    /// `application/ron` is an ACORN convention, not a registered media type.
    #[display("application/ron")]
    Ron,
    /// Rust Source Code (RS)
    #[display("text/rust")]
    Rust,
    /// Safetensors weights
    ///
    /// See <https://github.com/huggingface/safetensors> for more information
    #[display("application/vnd.safetensors")]
    Safetensors,
    /// SBOM (Software Bill of Materials)
    ///
    /// See <https://cyclonedx.org/> for more information
    #[display("application/spdx+json")]
    Sbom,
    /// 7-Zip archive.
    #[display("application/x-7z-compressed")]
    SevenZip,
    /// Scalable Vector Graphic (SVG)
    #[display("image/svg+xml")]
    Svg,
    /// Tape archive.
    #[display("application/x-tar")]
    Tar,
    /// Plain Text
    ///
    /// Just plain old text
    #[display("text/plain")]
    #[serde(alias = "txt")]
    Text,
    /// Tom's Obvious Minimal Language (TOML)
    ///
    /// See <https://toml.io/>
    #[display("application/toml")]
    Toml,
    /// TrueType Font (TTF)
    #[display("font/ttf")]
    Ttf,
    /// Resource Description Framework Turtle syntax.
    #[display("text/turtle")]
    #[serde(alias = "ttl")]
    Turtle,
    /// WebP image.
    #[display("image/webp")]
    Webp,
    /// YAML Ain't Markup Language (YAML)
    ///
    /// See <https://yaml.org/>
    #[display("application/yaml")]
    #[serde(alias = "yml")]
    Yaml,
    /// Zero Overhead Notation (ZON)
    ///
    /// ZON encodes the JSON data model for compact LLM contexts.
    /// See [`PromptHydrator`](https://docs.rs/acorn-lib/latest/acorn/agent/struct.PromptHydrator.html) for its model-facing use.
    #[display("text/zonf")]
    #[serde(alias = "zonf")]
    Zon,
    /// ZIP Archive
    ///
    /// See <https://en.wikipedia.org/wiki/ZIP_(file_format)>
    #[display("application/zip")]
    Zip,
    /// Zstandard-compressed data.
    #[display("application/zstd")]
    Zstd,
    /// Unknown MIME type
    #[display("application/vnd.{}", _0)]
    Vendor(String),
    /// Unknown MIME type
    #[display("application/octet-stream")]
    Unknown(String),
}
/// Cryptographic checksum value paired with its algorithm.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Checksum {
    /// The algorithm used to produce the checksum.
    pub algorithm: ChecksumAlgorithm,
    /// Lowercase hexadecimal digest value.
    #[serde(rename = "checksumValue")]
    pub checksum_value: String,
}
/// Semantic version.
///
/// See <https://semver.org/>.
#[derive(Builder, Clone, Copy, Debug, Deserialize, Display, Eq, Ord, PartialEq, PartialOrd, Serialize, JsonSchema)]
#[builder(start_fn = init)]
#[display("{}.{}.{}", major, minor, patch)]
pub struct SemanticVersion {
    /// Version when you make incompatible API changes.
    #[builder(default = 0)]
    pub major: u32,
    /// Version when you add functionality in a backward compatible manner.
    #[builder(default = 0)]
    pub minor: u32,
    /// Version when you make backward compatible bug fixes.
    #[builder(default = 0)]
    pub patch: u32,
}
#[cfg(feature = "std")]
impl StringConversion for &Path {
    fn collapse_whitespace(&self) -> String {
        <Path as StringConversion>::collapse_whitespace(self)
    }
    fn file_name_with_parent(&self) -> String {
        <Path as StringConversion>::file_name_with_parent(self)
    }
    fn percent_encode(&self) -> String {
        <Path as StringConversion>::percent_encode(self)
    }
    fn sluggify(&self) -> String {
        <Path as StringConversion>::sluggify(self)
    }
    fn to_absolute_path(&self) -> String {
        <Path as StringConversion>::to_absolute_path(self)
    }
    fn to_ascii_alphanumeric(&self) -> String {
        <Path as StringConversion>::to_ascii_alphanumeric(self)
    }
    fn to_cross_platform_path(&self) -> String {
        <Path as StringConversion>::to_cross_platform_path(self)
    }
    fn truncate_utf8(&self, max_bytes: usize) -> String {
        <Path as StringConversion>::truncate_utf8(self, max_bytes)
    }
}
impl StringConversion for &str {
    fn as_day(&self) -> Option<&str> {
        <str as StringConversion>::as_day(self)
    }
    fn collapse_whitespace(&self) -> String {
        <str as StringConversion>::collapse_whitespace(self)
    }
    #[cfg(feature = "std")]
    fn file_name_with_parent(&self) -> String {
        <str as StringConversion>::file_name_with_parent(self)
    }
    fn percent_encode(&self) -> String {
        <str as StringConversion>::percent_encode(self)
    }
    fn sluggify(&self) -> String {
        <str as StringConversion>::sluggify(self)
    }
    #[cfg(feature = "std")]
    fn to_absolute_path(&self) -> String {
        <str as StringConversion>::to_absolute_path(self)
    }
    fn to_ascii_alphanumeric(&self) -> String {
        <str as StringConversion>::to_ascii_alphanumeric(self)
    }
    fn to_complete_date(&self) -> Option<&str> {
        <str as StringConversion>::to_complete_date(self)
    }
    #[cfg(feature = "std")]
    fn to_cross_platform_path(&self) -> String {
        <str as StringConversion>::to_cross_platform_path(self)
    }
    fn truncate_utf8(&self, max_bytes: usize) -> String {
        <str as StringConversion>::truncate_utf8(self, max_bytes)
    }
}
impl fmt::Display for Checksum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.checksum_value)
    }
}
impl From<&str> for Checksum {
    fn from(value: &str) -> Self {
        value
            .split_once(':')
            .filter(|(_, checksum_value)| !checksum_value.is_empty())
            .map(|(algorithm, checksum_value)| Checksum {
                algorithm: ChecksumAlgorithm::from(algorithm),
                checksum_value: checksum_value.to_string(),
            })
            .unwrap_or_else(|| Checksum {
                algorithm: ChecksumAlgorithm::default(),
                checksum_value: value.to_string(),
            })
    }
}
impl From<String> for Checksum {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}
impl From<&str> for ChecksumAlgorithm {
    fn from(value: &str) -> Self {
        match value.to_lowercase().as_str() {
            | "sha256" => ChecksumAlgorithm::Sha256,
            | "md5" => ChecksumAlgorithm::Md5,
            | "sha1" => ChecksumAlgorithm::Sha1,
            | "sha512" => ChecksumAlgorithm::Sha512,
            | "md2" => ChecksumAlgorithm::Md2,
            | "md4" => ChecksumAlgorithm::Md4,
            | "md6" => ChecksumAlgorithm::Md6,
            | "sha224" => ChecksumAlgorithm::Sha224,
            | "sha384" => ChecksumAlgorithm::Sha384,
            | _ => ChecksumAlgorithm::default(),
        }
    }
}
impl From<String> for ChecksumAlgorithm {
    fn from(value: String) -> Self {
        ChecksumAlgorithm::from(value.as_str())
    }
}
impl<T: AsRef<str>> From<T> for License
where
    T: ToString,
{
    /// Convert SPDX standard indentifier to associated `License` value
    /// ### Notes
    /// - Custom license identifiers (i.e., start with `LicenseRef-`) are mapped to `License::Proprietary`
    /// - `"Public Domain"`, which is not a valid SPDX identifier is mapped to `License::PublicDomain`
    /// - `"Unknown"`, which is not a valid SPDX identifier is mapped to `License::Unknown`
    /// - `"Various"`, which is not a valid SPDX identifier is mapped to `License::Various`
    fn from(value: T) -> Self {
        match value.as_ref().to_lowercase().as_str() {
            | "agpl-3.0-only" => License::Agpl3Only,
            | "apache-2.0" => License::Apache2,
            | "bsd-2-clause" | "bsd-3-clause" => License::Bsd3Clause,
            | "cc0-1.0" | "creative commons cc-0" => License::CreativeCommons,
            | "gpl-1.0-or-later" | "gpl-2.0-only" => License::Gpl2Only,
            | "gpl-2.0-with-classpath-exception" => License::Gpl2WithClasspathException,
            | "gpl-3.0-only" => License::Gpl3Only,
            | "gpl-3.0-or-later" => License::Gpl3OrLater,
            | "lgpl-2.1-only" => License::Lgpl21Only,
            | "lppl-1.3c" => License::Lppl13c,
            | "mit" => License::Mit,
            | "postgresql" => License::PostgreSql,
            | "proprietary" | "licenseref-proprietary" => License::Proprietary,
            | "psf-based" => License::PsfBased,
            | "psf-2.0" => License::Psf2,
            | "public-domain" | "public domain" => License::PublicDomain,
            | "various" => License::Various,
            | "w3c" => License::W3C,
            | _ => License::Unknown,
        }
    }
}
#[cfg(feature = "std")]
impl AsRef<std::ffi::OsStr> for MimeType {
    fn as_ref(&self) -> &std::ffi::OsStr {
        std::ffi::OsStr::new(self.file_type_ref())
    }
}
impl From<&str> for MimeType {
    /// Returns a `MimeType` value based on the file extension of the given file name.
    ///
    /// # Supported MIME types
    ///
    /// | File Extension | MIME Type |
    /// | --- | --- |
    /// | cff | application/yaml |
    /// | csv | text/csv |
    /// | html | text/html |
    /// | jpg | image/jpeg |
    /// | jpeg | image/jpeg |
    /// | json | application/json |
    /// | jsonc | application/jsonc |
    /// | jsonl | application/x-ndjson |
    /// | jsonld | application/ld+json |
    /// | md | text/markdown |
    /// | ndjson | application/x-ndjson |
    /// | otf | font/otf |
    /// | ttf | font/ttf |
    /// | pdf | application/pdf |
    /// | pikchr | text/x-pikchr |
    /// | png | image/png |
    /// | pt | application/vnd.pytorch.model |
    /// | pth | application/vnd.pytorch.model |
    /// | pptx | application/vnd.openxmlformats-officedocument.presentationml.presentation |
    /// | rs | text/rust |
    /// | svg | image/svg+xml |
    /// | webp | image/webp |
    /// | toml | application/toml |
    /// | txt | text/plain |
    /// | yaml | application/yaml |
    /// | zonf | text/zonf |
    /// | zip | application/zip |
    fn from(value: &str) -> Self {
        let name = value.trim().to_lowercase();
        let extension = file_extension(name.clone());
        let file_type = extension.clone().unwrap_or_else(|| name.clone());
        match file_type.as_str() {
            | "cff" => MimeType::Cff,
            | "csv" => MimeType::Csv,
            | "doc" => MimeType::Doc,
            | "docx" | "docm" => MimeType::Docx,
            | "epub" => MimeType::Epub,
            | "gguf" => MimeType::Gguf,
            | "gz" => MimeType::Gzip,
            | "htm" | "html" => MimeType::Html,
            | "jpg" | "jpeg" => MimeType::Jpeg,
            | "json" => MimeType::Json,
            | "jsonc" => MimeType::Jsonc,
            | "jsonl" | "ndjson" => MimeType::JsonLines,
            | "jsonld" | "json-ld" => MimeType::LdJson,
            | "md" | "markdown" => MimeType::Markdown,
            | "onnx" => MimeType::Onnx,
            | "odp" => MimeType::Odp,
            | "ods" => MimeType::Ods,
            | "odt" => MimeType::Odt,
            | "otf" => MimeType::Otf,
            | "ttf" => MimeType::Ttf,
            | "parquet" => MimeType::Parquet,
            | "pdf" => MimeType::Pdf,
            | "pikchr" => MimeType::Pikchr,
            | "png" => MimeType::Png,
            | "pt" | "pth" => MimeType::Pytorch,
            | "ppt" | "pps" | "pot" => MimeType::Ppt,
            | "powerpoint" if extension.is_none() => MimeType::Powerpoint,
            | "pptx" | "pptm" | "ppsx" | "ppsm" => MimeType::Powerpoint,
            | "prompt" => MimeType::Prompt,
            | "rdf" | "rdfxml" | "rdf-xml" => MimeType::RdfXml,
            | "rhai" => MimeType::Rhai,
            | "ron" => MimeType::Ron,
            | "rtf" => MimeType::Rtf,
            | "rs" => MimeType::Rust,
            | "safetensors" => MimeType::Safetensors,
            | "7z" => MimeType::SevenZip,
            | "spdx.json" => MimeType::Sbom,
            | "svg" => MimeType::Svg,
            | "webp" => MimeType::Webp,
            | "tar" => MimeType::Tar,
            | "toml" => MimeType::Toml,
            | "ttl" | "turtle" => MimeType::Turtle,
            | "txt" => MimeType::Text,
            | "xls" | "xlsb" | "xlsm" | "xlsx" => MimeType::Excel,
            | "yml" | "yaml" => MimeType::Yaml,
            | "zip" => MimeType::Zip,
            | "zon" if extension.is_none() => MimeType::Zon,
            | "zonf" => MimeType::Zon,
            | "zst" | "tzst" => MimeType::Zstd,
            | value if extension.is_some() => MimeType::Vendor(value.to_string()),
            | _ => MimeType::Unknown(name),
        }
    }
}
impl From<&String> for MimeType {
    fn from(value: &String) -> Self {
        Self::from(value.as_str())
    }
}
#[cfg(feature = "std")]
impl From<anydoc::Format> for MimeType {
    fn from(value: anydoc::Format) -> Self {
        match value {
            | anydoc::Format::Csv => Self::Csv,
            | anydoc::Format::Doc => Self::Doc,
            | anydoc::Format::Docx => Self::Docx,
            | anydoc::Format::Epub => Self::Epub,
            | anydoc::Format::Excel => Self::Excel,
            | anydoc::Format::Odp => Self::Odp,
            | anydoc::Format::Ods => Self::Ods,
            | anydoc::Format::Odt => Self::Odt,
            | anydoc::Format::Pdf => Self::Pdf,
            | anydoc::Format::Ppt => Self::Ppt,
            | anydoc::Format::Pptx => Self::Powerpoint,
            | anydoc::Format::Rtf => Self::Rtf,
        }
    }
}
impl From<String> for MimeType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}
impl FromStr for MimeType {
    type Err = AcornError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match Self::from(value) {
            | Self::Unknown(_) | Self::Vendor(_) => Err(AcornError::new(format!("Unsupported file format '{value}'"))),
            | format => Ok(format),
        }
    }
}
impl MimeType {
    /// Line that opens and closes TOML front matter.
    pub const TOML_FRONTMATTER_DELIMITER: &str = "+++";
    /// Line that opens and closes YAML front matter.
    pub const YAML_FRONTMATTER_DELIMITER: &str = "---";
    /// Decode front matter written in this format into a JSON value.
    ///
    /// [`MimeType::Toml`] front matter sits between `+++` lines and [`MimeType::Yaml`] front matter between `---` lines;
    /// every other type is rejected.
    /// ### Example
    /// ```rust
    /// use acorn_core::util::MimeType;
    /// use serde_json::json;
    ///
    /// assert_eq!(MimeType::Toml.decode_frontmatter("title = \"ACORN\""), Ok(json!({"title": "ACORN"})));
    /// assert!(MimeType::Json.decode_frontmatter("{}").is_err());
    /// ```
    pub fn decode_frontmatter(&self, value: &str) -> Result<Value, String> {
        match self {
            | Self::Toml => decode_toml_value(value),
            | Self::Yaml => serde_norway::from_str::<Value>(value).map_err(|why| why.to_string()),
            | _ => Err(format!("{} front matter is not supported", self.file_type_ref())),
        }
    }
    /// Name of the document format that Oakley can suggest changes to, or `None` for every other type.
    /// ### Example
    /// ```rust
    /// use acorn_core::util::MimeType;
    ///
    /// assert_eq!(MimeType::from("activity.zonf").document_format(), Some("zon"));
    /// assert_eq!(MimeType::from("Cargo.toml").document_format(), None);
    /// ```
    pub const fn document_format(&self) -> Option<&'static str> {
        match self {
            | Self::Json => Some("json"),
            | Self::Jsonc => Some("jsonc"),
            | Self::Markdown => Some("markdown"),
            | Self::Yaml => Some("yaml"),
            | Self::Zon => Some("zon"),
            | _ => None,
        }
    }
    /// Encode a JSON value as front matter in this format.
    /// ### Note
    /// TOML front matter omits null values; see [`encode_toml_value`]. Types other than
    /// [`MimeType::Toml`] and [`MimeType::Yaml`] are rejected.
    pub fn encode_frontmatter(&self, value: &Value) -> Result<String, String> {
        match self {
            | Self::Toml => encode_toml_value(value),
            | Self::Yaml => serde_norway::to_string(value).map_err(|why| why.to_string()),
            | _ => Err(format!("{} front matter is not supported", self.file_type_ref())),
        }
    }
    /// Require this MIME type to be one of the formats supported by an operation.
    pub fn ensure_supported(&self, supported: &[Self], operation: &str) -> AcornResult<()> {
        match supported.contains(self) {
            | true => Ok(()),
            | false => Err(AcornError::new(format!("{operation} does not support {}", self.file_type()))),
        }
    }
    /// File extensions recognized for this type, with the canonical extension first.
    pub fn file_extensions(&self) -> Vec<&str> {
        match self {
            | Self::Docx => vec!["docx", "docm"],
            | Self::Excel => vec!["xlsx", "xls", "xlsb", "xlsm"],
            | Self::Html => vec!["html", "htm"],
            | Self::Jpeg => vec!["jpeg", "jpg"],
            | Self::JsonLines => vec!["jsonl", "ndjson"],
            | Self::LdJson => vec!["jsonld", "json-ld"],
            | Self::Markdown => vec!["md", "markdown"],
            | Self::Powerpoint => vec!["pptx", "pptm", "ppsx", "ppsm"],
            | Self::Ppt => vec!["ppt", "pps", "pot"],
            | Self::Pytorch => vec!["pt", "pth"],
            | Self::RdfXml => vec!["rdf", "rdfxml", "rdf-xml"],
            | Self::Turtle => vec!["ttl", "turtle"],
            | Self::Yaml => vec!["yaml", "yml"],
            | Self::Zstd => vec![self.file_type_ref(), "zst", "tzst"],
            | Self::OciLayer(_) | Self::Unknown(_) => Vec::new(),
            | _ => vec![self.file_type_ref()],
        }
    }
    /// Returns the file type as a string
    /// ### Example
    /// ```rust
    /// use acorn_core::util::MimeType;
    ///
    /// let mime = MimeType::Cff;
    /// assert_eq!(mime.file_type(), "cff");
    /// ```
    pub fn file_type(&self) -> String {
        self.file_type_ref().to_string()
    }
    /// Returns the canonical ACORN format name used by structured-data operations.
    pub fn format_name(&self) -> Option<String> {
        match self {
            | Self::Cff | Self::Json | Self::Jsonc | Self::Toml | Self::Yaml => Some(self.file_type_ref().to_string()),
            | Self::LdJson => Some("json-ld".to_string()),
            | Self::Markdown => Some("markdown".to_string()),
            | Self::RdfXml => Some("rdf-xml".to_string()),
            | Self::Text => Some("text".to_string()),
            | Self::Turtle => Some("turtle".to_string()),
            | Self::Zon => Some("zon".to_string()),
            | _ => None,
        }
    }
    pub(super) fn file_type_ref(&self) -> &str {
        match self {
            | MimeType::Cff => "cff",
            | MimeType::Csv => "csv",
            | MimeType::Doc => "doc",
            | MimeType::Docx => "docx",
            | MimeType::Epub => "epub",
            | MimeType::Excel => "xlsx",
            | MimeType::Gguf => "gguf",
            | MimeType::Gzip => "tar.gz",
            | MimeType::Html => "html",
            | MimeType::Jpeg => "jpeg",
            | MimeType::Json => "json",
            | MimeType::Jsonc => "jsonc",
            | MimeType::JsonLines => "jsonl",
            | MimeType::LdJson => "jsonld",
            | MimeType::Markdown => "md",
            | MimeType::ModelCard => "modelcard",
            | MimeType::Onnx => "onnx",
            | MimeType::Odp => "odp",
            | MimeType::Ods => "ods",
            | MimeType::Odt => "odt",
            | MimeType::Otf => "otf",
            | MimeType::Ttf => "ttf",
            | MimeType::Parquet => "parquet",
            | MimeType::Pdf => "pdf",
            | MimeType::Pikchr => "pikchr",
            | MimeType::Png => "png",
            | MimeType::Ppt => "ppt",
            | MimeType::Pytorch => "pt",
            | MimeType::Powerpoint => "pptx",
            | MimeType::Prompt => "prompt",
            | MimeType::RdfXml => "rdf",
            | MimeType::Rhai => "rhai",
            | MimeType::Ron => "ron",
            | MimeType::Rtf => "rtf",
            | MimeType::Rust => "rs",
            | MimeType::Safetensors => "safetensors",
            | MimeType::Sbom => "spdx.json",
            | MimeType::SevenZip => "7z",
            | MimeType::Svg => "svg",
            | MimeType::Tar => "tar",
            | MimeType::Text => "txt",
            | MimeType::Toml => "toml",
            | MimeType::Turtle => "ttl",
            | MimeType::Webp => "webp",
            | MimeType::Yaml => "yaml",
            | MimeType::Zon => "zonf",
            | MimeType::Zip => "zip",
            | MimeType::Zstd => "tar.zst",
            | MimeType::Vendor(extension) => extension,
            | _ => "unknown-file-type",
        }
    }
    /// Line that opens and closes front matter in this format: `+++` for TOML and `---` for YAML.
    /// ### Example
    /// ```rust
    /// use acorn_core::util::MimeType;
    ///
    /// assert_eq!(MimeType::Toml.frontmatter_delimiter(), Some("+++"));
    /// assert_eq!(MimeType::Json.frontmatter_delimiter(), None);
    /// ```
    pub fn frontmatter_delimiter(&self) -> Option<&'static str> {
        match self {
            | Self::Toml => Some(Self::TOML_FRONTMATTER_DELIMITER),
            | Self::Yaml => Some(Self::YAML_FRONTMATTER_DELIMITER),
            | _ => None,
        }
    }
    /// Prism grammar that highlights this type, or `None` when the highlighter should detect the language itself.
    /// ### Example
    /// ```rust
    /// use acorn_core::util::MimeType;
    ///
    /// assert_eq!(MimeType::from("notes.md").highlight_language(), Some("markdown"));
    /// assert_eq!(MimeType::from("deploy.SH").highlight_language(), Some("bash"));
    /// assert_eq!(MimeType::from("flow.pikchr").highlight_language(), Some("pikchr"));
    /// assert_eq!(MimeType::from("cover.png").highlight_language(), None);
    /// ```
    pub fn highlight_language(&self) -> Option<&'static str> {
        match self {
            | Self::Html => Some("markup"),
            | Self::Json | Self::JsonLines | Self::Sbom => Some("json"),
            | Self::Markdown => Some("markdown"),
            | Self::Pikchr => Some("pikchr"),
            | Self::Vendor(extension) => match extension.as_str() {
                | "diff" | "patch" => Some("diff"),
                | "py" => Some("python"),
                | "sh" => Some("bash"),
                | _ => None,
            },
            | Self::Yaml => Some("yaml"),
            | _ => None,
        }
    }
    /// Resolve a textual MIME type from a path, falling back to content inference. HTML counts as plain text here.
    #[cfg(feature = "std")]
    pub fn from_path_or_content(path: &Path, content: &str) -> Self {
        let detected = Self::from(path.to_string_lossy().as_ref());
        match detected.is_html() || detected.is_unknown() || detected.is_vendor() {
            | true => Self::infer_from(content),
            | false => detected,
        }
    }
    /// Infer a MIME type from file content using host-backed format detection.
    #[cfg(feature = "std")]
    pub fn infer(bytes: &[u8]) -> Option<Self> {
        anydoc::Format::from_bytes(bytes)
            .map(Self::from)
            .or_else(|| {
                infer::get(bytes).and_then(|kind| match kind.mime_type() {
                    | "application/gzip" | "application/x-gzip" => Some(Self::Gzip),
                    | "application/pdf" => Some(Self::Pdf),
                    | "application/x-7z-compressed" => Some(Self::SevenZip),
                    | "application/zip" => Some(Self::Zip),
                    | "application/x-tar" => Some(Self::Tar),
                    | "application/zstd" | "application/x-zstd" => Some(Self::Zstd),
                    | "image/jpeg" => Some(Self::Jpeg),
                    | "image/png" => Some(Self::Png),
                    | _ => None,
                })
            })
            .or_else(|| is_rhai_source(bytes).then_some(Self::Rhai))
    }
    /// Infer a supported textual file type from in-memory content.
    pub fn infer_from(content: &str) -> Self {
        match serde_json::from_str::<Value>(content).is_ok() {
            | true => Self::Json,
            | false if detect_json(content) => Self::Jsonc,
            | false if is_research_activity_markdown(content) => Self::Markdown,
            | false if is_research_activity_yaml(content) => Self::Yaml,
            | false if is_research_activity_toml(content) => Self::Toml,
            | false if is_research_activity_zon(content) => Self::Zon,
            | false => Self::Text,
        }
    }
    /// Return whether this MIME type is an archive format supported by export operations.
    pub fn is_archive(&self) -> bool {
        matches!(self, Self::Gzip | Self::SevenZip | Self::Tar | Self::Zip)
    }
    /// Whether this MIME type is an image accepted by the browser workspace.
    pub fn is_image(&self) -> bool {
        self.is_raster_image() || self.is_svg()
    }
    /// Whether this MIME type is media rather than editable text: an image or a PDF.
    /// ### Example
    /// ```rust
    /// use acorn_core::util::MimeType;
    ///
    /// assert!(MimeType::from("cover.png").is_media());
    /// assert!(MimeType::from("brief.pdf").is_media());
    /// assert!(!MimeType::from("flow.pikchr").is_media());
    /// ```
    pub fn is_media(&self) -> bool {
        self.is_image() || self.is_pdf()
    }
    /// Return whether this file type is accepted as OCI model content.
    pub fn is_model_resource(&self) -> bool {
        match self {
            | Self::Gguf | Self::Json | Self::Jsonc | Self::Onnx | Self::Pytorch | Self::Safetensors | Self::Text => true,
            | Self::Vendor(extension) => matches!(extension.as_str(), "model" | "tiktoken"),
            | Self::Unknown(name) => name.ends_with("tokenizer_config"),
            | _ => false,
        }
    }
    /// Whether this MIME type is a raster image accepted by the browser workspace.
    pub fn is_raster_image(&self) -> bool {
        matches!(self, Self::Png | Self::Jpeg | Self::Webp)
    }
    /// Return whether this MIME type is supported by repository automation.
    pub fn is_repository_file(&self) -> bool {
        self.is_cff()
            || self.is_json()
            || self.is_jsonc()
            || self.is_ld_json()
            || self.is_markdown()
            || self.is_rdf_xml()
            || self.is_turtle()
            || self.is_yaml()
            || self.is_zon()
    }
    /// Return whether a path can be analyzed as a metadata check input.
    #[cfg(feature = "std")]
    pub fn is_supported_metadata_path(path: &Path) -> bool {
        let media_type = Self::from(path.to_string_lossy().as_ref());
        media_type.is_json()
            || media_type.is_jsonc()
            || media_type.is_markdown()
            || media_type.is_pdf()
            || media_type.is_yaml()
            || media_type.is_zon()
            || path.file_name().is_some_and(|name| name == "Kitfile")
    }
    /// Whether this MIME type is a text format shown as source rather than parsed: CSV, a diff or patch, HTML, JSON
    /// Lines, Python or shell.
    /// ### Example
    /// ```rust
    /// use acorn_core::util::MimeType;
    ///
    /// assert!(MimeType::from("_assets/rows.CSV").is_text_asset());
    /// assert!(MimeType::from("fix.patch").is_text_asset());
    /// assert!(!MimeType::from("notes.md").is_text_asset());
    /// ```
    pub fn is_text_asset(&self) -> bool {
        match self {
            | Self::Csv | Self::Html | Self::JsonLines => true,
            | Self::Vendor(extension) => matches!(extension.as_str(), "diff" | "patch" | "py" | "sh"),
            | _ => false,
        }
    }
    /// Whether this MIME type is a viewable document asset: a workspace image, a PDF, a Pikchr diagram, or a
    /// [text asset](MimeType::is_text_asset).
    /// ### Example
    /// ```rust
    /// use acorn_core::util::MimeType;
    ///
    /// assert!(MimeType::from("_assets/flow.pikchr").is_viewable_asset());
    /// assert!(MimeType::from("brief.PDF").is_viewable_asset());
    /// assert!(MimeType::from("rows.csv").is_viewable_asset());
    /// assert!(!MimeType::from("notes.md").is_viewable_asset());
    /// ```
    pub fn is_viewable_asset(&self) -> bool {
        self.is_image() || self.is_pdf() || self.is_pikchr() || self.is_text_asset()
    }
    /// Return the short format key used by metadata operations.
    pub fn metadata_format_key(&self) -> &str {
        match self {
            | Self::LdJson => "json-ld",
            | Self::Markdown => "markdown",
            | Self::Powerpoint => "powerpoint",
            | Self::RdfXml => "rdf-xml",
            | Self::Text => "text",
            | Self::Turtle => "turtle",
            | Self::Zon => "zon",
            | other => other.file_type_ref(),
        }
    }
    /// Whether bytes begin with the expected signature for a supported raster image or PDF.
    pub fn signature(&self, bytes: &[u8]) -> bool {
        match self {
            | Self::Pdf => bytes.starts_with(b"%PDF-"),
            | Self::Png => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
            | Self::Jpeg => bytes.starts_with(&[0xff, 0xd8, 0xff]),
            | Self::Webp => bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP"),
            | _ => false,
        }
    }
}
#[cfg(feature = "alloc")]
impl<T: MarkdownSupport + MarkdownLabel> MarkdownSupport for OneOrMany<T> {
    fn to_markdown(&self) -> String {
        match self {
            | Self::One(value) => format!("- {}\n{}", T::LABEL, value.to_markdown().with_additional_indent(2)),
            | Self::Many(values) => {
                let items = values
                    .iter()
                    .map(|value| format!("- {}\n{}", T::LABEL, value.to_markdown().with_additional_indent(2)));
                items.collect::<Vec<_>>().join("\n")
            }
        }
    }
}
impl<P: AsRef<str>> MarkdownSupport for Option<Vec<P>> {
    fn to_markdown(&self) -> String {
        match &self {
            | Some(values) => values.to_markdown(),
            | None => "[]".to_string(),
        }
    }
}
impl ParseOptionsExt for ParseOptions {
    fn strict_jsonc() -> Self {
        Self {
            allow_comments: true,
            allow_trailing_commas: true,
            allow_loose_object_property_names: false,
            allow_missing_commas: false,
            allow_single_quoted_strings: false,
            allow_hexadecimal_numbers: false,
            allow_unary_plus_numbers: false,
        }
    }
}
#[cfg(feature = "std")]
impl StringConversion for Path {
    fn collapse_whitespace(&self) -> String {
        self.as_os_str().to_string_lossy().as_ref().collapse_whitespace()
    }
    fn file_name_with_parent(&self) -> String {
        file_name_with_parent(self)
    }
    fn percent_encode(&self) -> String {
        self.as_os_str().to_string_lossy().as_ref().percent_encode()
    }
    fn sluggify(&self) -> String {
        self.as_os_str().to_string_lossy().as_ref().sluggify()
    }
    fn to_absolute_path(&self) -> String {
        to_absolute_path(self)
    }
    fn to_ascii_alphanumeric(&self) -> String {
        to_ascii_alphanumeric(self.as_os_str().to_string_lossy().as_ref())
    }
    fn to_cross_platform_path(&self) -> String {
        cross_platform_path(self)
    }
    fn truncate_utf8(&self, max_bytes: usize) -> String {
        self.as_os_str().to_string_lossy().as_ref().truncate_utf8(max_bytes)
    }
}
#[cfg(feature = "std")]
impl StringConversion for PathBuf {
    fn collapse_whitespace(&self) -> String {
        self.to_string_lossy().as_ref().collapse_whitespace()
    }
    fn file_name_with_parent(&self) -> String {
        file_name_with_parent(self)
    }
    fn percent_encode(&self) -> String {
        self.to_string_lossy().as_ref().percent_encode()
    }
    fn sluggify(&self) -> String {
        <Path as StringConversion>::sluggify(self)
    }
    fn to_absolute_path(&self) -> String {
        to_absolute_path(self)
    }
    fn to_ascii_alphanumeric(&self) -> String {
        to_ascii_alphanumeric(self.to_string_lossy().as_ref())
    }
    fn to_cross_platform_path(&self) -> String {
        cross_platform_path(self)
    }
    fn truncate_utf8(&self, max_bytes: usize) -> String {
        self.to_string_lossy().as_ref().truncate_utf8(max_bytes)
    }
}
impl Default for SemanticVersion {
    fn default() -> Self {
        SemanticVersion::init().build()
    }
}
impl From<&str> for SemanticVersion {
    /// Parses a string into a `SemanticVersion` value
    ///
    /// ### Example
    /// ```rust
    /// use acorn_core::util::SemanticVersion;
    ///
    /// let version = SemanticVersion::from("1.2.3");
    /// assert_eq!(version.minor, 2);
    /// ```
    fn from(value: &str) -> Self {
        let token = value
            .split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .find(|x: &&str| x.chars().any(|c: char| c.is_ascii_digit()))
            .unwrap_or("");
        let parts = token
            .split('.')
            .filter(|x: &&str| !x.is_empty())
            .map(|x: &str| x.parse::<u32>())
            .collect::<Vec<_>>();
        match parts.as_slice() {
            | [Ok(major), Ok(minor), Ok(patch)] => SemanticVersion::init().major(*major).minor(*minor).patch(*patch).build(),
            | [Ok(major), Ok(minor)] => SemanticVersion::init().major(*major).minor(*minor).build(),
            | [Ok(major)] => SemanticVersion::init().major(*major).build(),
            | _ => SemanticVersion::default(),
        }
    }
}
impl From<(u64, u64, u64)> for SemanticVersion {
    fn from(value: (u64, u64, u64)) -> Self {
        Self::init()
            .major(u32::try_from(value.0).unwrap_or(u32::MAX))
            .minor(u32::try_from(value.1).unwrap_or(u32::MAX))
            .patch(u32::try_from(value.2).unwrap_or(u32::MAX))
            .build()
    }
}
impl PartialEq<(u64, u64, u64)> for SemanticVersion {
    fn eq(&self, other: &(u64, u64, u64)) -> bool {
        (u64::from(self.major), u64::from(self.minor), u64::from(self.patch)) == *other
    }
}
impl PartialOrd<(u64, u64, u64)> for SemanticVersion {
    fn partial_cmp(&self, other: &(u64, u64, u64)) -> Option<core::cmp::Ordering> {
        Some((u64::from(self.major), u64::from(self.minor), u64::from(self.patch)).cmp(other))
    }
}
impl SemanticVersion {
    /// Extract a canonical semantic version from the first line with the supplied prefix.
    pub fn extract(source: impl AsRef<str>, prefix: &str) -> Option<Self> {
        source
            .as_ref()
            .lines()
            .find(|line| line.trim_start().starts_with(prefix))
            .and_then(|line| line.trim().strip_prefix(prefix))
            .and_then(|version| Self::parse_exact(version).ok())
    }
    /// Parse the numeric components of a semantic version string
    pub fn from_string(value: impl AsRef<str>) -> Self {
        Self::from(value.as_ref())
    }
    // TODO: Add support for resolve version globs (e.g., `1.2.*` or `1.*` or `*`)
    /// Validate that this version satisfies a required minimum version.
    pub fn is_supported(&self, minimum: Self) -> Result<(), ValidationError> {
        (*self >= minimum)
            .then_some(())
            .ok_or_else(|| ValidationError::new("version").with_message(format!("found {self}; minimum supported version is {minimum}")))
    }
    /// Parse a canonical numeric semantic version with one to three components.
    pub fn parse_exact(value: impl AsRef<str>) -> Result<Self, ValidationError> {
        let component = |part: &str| {
            let is_numeric = !part.is_empty() && part.chars().all(|character| character.is_ascii_digit());
            let is_canonical = part.len() == 1 || !part.starts_with('0');
            (is_numeric && is_canonical).then(|| part.parse::<u32>().ok()).flatten()
        };
        let components = value.as_ref().split('.').map(component).collect::<Option<Vec<_>>>();
        let parsed = match components.as_deref() {
            | Some([major]) => Some((*major, 0, 0)),
            | Some([major, minor]) => Some((*major, *minor, 0)),
            | Some([major, minor, patch]) => Some((*major, *minor, *patch)),
            | _ => None,
        };
        parsed
            .map(|(major, minor, patch)| SemanticVersion::init().major(major).minor(minor).patch(patch).build())
            .ok_or_else(|| ValidationError::new("version").with_message("Provide valid semantic version"))
    }
}
impl MarkdownSupport for str {
    fn to_markdown(&self) -> String {
        self.to_string()
    }
}
impl StringConversion for str {
    fn as_day(&self) -> Option<&str> {
        self.get(..10).and_then(<str as StringConversion>::to_complete_date)
    }
    fn collapse_whitespace(&self) -> String {
        self.split_whitespace().collect::<Vec<_>>().join(" ")
    }
    #[cfg(feature = "std")]
    fn file_name_with_parent(&self) -> String {
        file_name_with_parent(Path::new(self))
    }
    fn percent_encode(&self) -> String {
        encode(self).into_owned()
    }
    fn sluggify(&self) -> String {
        let (slug, _) = self
            .trim()
            .to_ascii_lowercase()
            .chars()
            .fold((String::new(), false), |(mut value, separator), character| {
                if character.is_ascii_alphanumeric() {
                    value.push(character);
                    (value, false)
                } else if !value.is_empty() && !separator {
                    value.push('-');
                    (value, true)
                } else {
                    (value, separator)
                }
            });
        slug.trim_matches('-').to_string()
    }
    #[cfg(feature = "std")]
    fn to_absolute_path(&self) -> String {
        to_absolute_path(Path::new(self))
    }
    fn to_ascii_alphanumeric(&self) -> String {
        to_ascii_alphanumeric(self)
    }
    fn to_complete_date(&self) -> Option<&str> {
        (self.len() == 10 && DATE_TIME_PARSER.parse_date(self).is_ok()).then_some(self)
    }
    #[cfg(feature = "std")]
    fn to_cross_platform_path(&self) -> String {
        cross_platform_path(Path::new(self))
    }
    fn truncate_utf8(&self, max_bytes: usize) -> String {
        match self.len() <= max_bytes {
            | true => self.to_string(),
            | false => {
                let boundary = self
                    .char_indices()
                    .map(|(index, character)| index.saturating_add(character.len_utf8()))
                    .take_while(|end| *end <= max_bytes)
                    .last();
                boundary.and_then(|end| self.get(..end)).unwrap_or_default().to_string()
            }
        }
    }
}
impl StringExt for str {
    fn compact_lines(&self, comment: &str) -> String {
        self.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with(comment))
            .collect::<Vec<_>>()
            .join("\n")
    }
    fn is_numeric(&self) -> bool {
        self.chars().all(char::is_numeric)
    }
}
impl MarkdownSupport for String {
    fn to_markdown(&self) -> String {
        self.clone()
    }
}
impl StringConversion for String {
    fn as_day(&self) -> Option<&str> {
        <str as StringConversion>::as_day(self.as_str())
    }
    fn collapse_whitespace(&self) -> String {
        <str as StringConversion>::collapse_whitespace(self.as_str())
    }
    #[cfg(feature = "std")]
    fn file_name_with_parent(&self) -> String {
        <str as StringConversion>::file_name_with_parent(self.as_str())
    }
    fn percent_encode(&self) -> String {
        <str as StringConversion>::percent_encode(self.as_str())
    }
    fn sluggify(&self) -> String {
        <str as StringConversion>::sluggify(self.as_str())
    }
    #[cfg(feature = "std")]
    fn to_absolute_path(&self) -> String {
        <str as StringConversion>::to_absolute_path(self.as_str())
    }
    fn to_ascii_alphanumeric(&self) -> String {
        <str as StringConversion>::to_ascii_alphanumeric(self.as_str())
    }
    fn to_complete_date(&self) -> Option<&str> {
        <str as StringConversion>::to_complete_date(self.as_str())
    }
    #[cfg(feature = "std")]
    fn to_cross_platform_path(&self) -> String {
        <str as StringConversion>::to_cross_platform_path(self.as_str())
    }
    fn truncate_utf8(&self, max_bytes: usize) -> String {
        self.as_str().truncate_utf8(max_bytes)
    }
}
impl StringExt for String {
    fn compact_lines(&self, comment: &str) -> String {
        self.as_str().compact_lines(comment)
    }
    fn is_numeric(&self) -> bool {
        self.as_str().is_numeric()
    }
}
impl<T: AsRef<str>> StringInterpolation<T> for T
where
    T: ToString,
{
    fn replace_placeholder_with_string(&self, placeholder: &str, value: &str) -> String {
        match Regex::new(&format!(r"{{{{\s*{placeholder}\s*}}}}")) {
            | Ok(re) => re.replace_all(self.as_ref(), value).to_string(),
            | Err(_) => self.to_string(),
        }
    }
    fn with_additional_indent(&self, spaces: usize) -> String {
        let prefix = " ".repeat(spaces);
        self.to_string()
            .lines()
            .map(|line| format!("{prefix}{line}"))
            .collect::<Vec<_>>()
            .join(LINE_SEPARATOR)
    }
    fn with_indent(&self, spaces: usize) -> String {
        let prefix = " ".repeat(spaces);
        self.to_string()
            .lines()
            .map(|line| format!("{prefix}{}", line.trim_start()))
            .collect::<Vec<_>>()
            .join(LINE_SEPARATOR)
    }
}
impl<T: AsRef<str>> ToStringChunks<T> for T
where
    T: ToString,
{
    fn chunk(&self, size: usize) -> Vec<String> {
        self.as_ref()
            .as_bytes()
            .chunks(size)
            .filter_map(|chunk| String::from_utf8(chunk.to_vec()).ok())
            .collect::<Vec<_>>()
    }
}
impl ValueExt for Value {
    fn changed_paths(&self, other: &Self) -> Vec<String> {
        changed_value_paths(self, other, "")
    }
}
impl StringExt for Vec<&str> {
    fn compact_lines(&self, comment: &str) -> String {
        self.join("\n").compact_lines(comment)
    }
    fn is_numeric(&self) -> bool {
        self.iter().any(|value| value.is_numeric())
    }
    fn trim_and_compact(self) -> Self {
        self.into_iter().map(str::trim).filter(|value| !value.is_empty()).collect()
    }
}
impl<P: AsRef<str>> MarkdownSupport for Vec<P> {
    fn to_markdown(&self) -> String {
        if self.is_empty() {
            "[]".to_string()
        } else {
            self.iter()
                .map(|x| format!("{LINE_SEPARATOR}- {}", x.as_ref()))
                .collect::<Vec<String>>()
                .join("")
        }
    }
}
impl StringExt for Vec<String> {
    fn compact_lines(&self, comment: &str) -> String {
        self.join("\n").compact_lines(comment)
    }
    fn is_numeric(&self) -> bool {
        self.iter().any(|value| value.is_numeric())
    }
    fn trim_and_compact(self) -> Self {
        self.into_iter()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .collect()
    }
}
/// Decode a base32 Crockford string into a u128 value.
///
/// ### Note
/// - Accepts lowercase/uppercase
/// - Treats `O` as `0` and `I`/`L` as `1`
/// - Ignores `-`, `_`, and whitespace separators
///
/// ### Example
/// ```rust
/// use acorn_core::util::base32_crockford_decode;
///
/// let decoded = base32_crockford_decode("16j").unwrap();
/// assert_eq!(decoded, 1234);
/// ```
pub fn base32_crockford_decode(value: impl AsRef<str>) -> Option<u128> {
    const MODULUS: u128 = CROCKFORD_BASE32_ALPHABET.len() as u128;
    value
        .as_ref()
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '_')
        .try_fold(0u128, |acc, c| {
            crockford_digit(c).and_then(|digit| match acc.checked_mul(MODULUS) {
                | Some(value) => value.checked_add(digit),
                | None => None,
            })
        })
}
/// Returns a base32 encoded string using the [base 32 Crockford](https://www.crockford.com/base32.html) alphabet
/// ### Note
/// > Uses Crockford base32 alphabet (excludes I, L, O, U to avoid confusion)
///
/// ### Example
/// ```rust
/// use acorn_core::util::base32_crockford_encode;
///
/// let encoded = base32_crockford_encode(1234);
/// assert_eq!(encoded, "16j");
/// ```
pub fn base32_crockford_encode(value: u128) -> String {
    if value == 0 {
        "0".to_string()
    } else {
        const MODULUS: u128 = CROCKFORD_BASE32_ALPHABET.len() as u128;
        successors(Some(value), |&n| (n >= MODULUS).then_some(n / MODULUS))
            .map(|n| char::from(*CROCKFORD_BASE32_ALPHABET.get((n % MODULUS) as usize).unwrap_or(&0)))
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<String>()
            .to_ascii_lowercase()
    }
}
/// Convert ASCII letters into a case-insensitive glob pattern.
pub fn case_insensitive_glob(value: &str) -> String {
    value
        .chars()
        .map(|character| match character.is_ascii_alphabetic() {
            | true => format!("[{}{}]", character.to_ascii_lowercase(), character.to_ascii_uppercase()),
            | false => character.to_string(),
        })
        .collect()
}
fn changed_value_paths(before: &Value, after: &Value, path: &str) -> Vec<String> {
    match (before, after) {
        | (Value::Object(before), Value::Object(after)) => {
            let keys = before.keys().chain(after.keys()).collect::<BTreeSet<_>>();
            keys.into_iter()
                .flat_map(|key| {
                    changed_value_paths(
                        before.get(key).unwrap_or(&Value::Null),
                        after.get(key).unwrap_or(&Value::Null),
                        &format!("{path}.{key}"),
                    )
                })
                .collect()
        }
        | _ if before == after => Vec::new(),
        | _ => vec![path.trim_start_matches('.').to_string()],
    }
}
/// Returns true when any pattern exists in the haystack.
pub fn contains_any(patterns: &[&str], haystack: &str) -> bool {
    match AhoCorasick::new(patterns) {
        | Ok(matcher) => matcher.is_match(haystack),
        | Err(_) => false,
    }
}
/// Returns true when haystack contains a prefix and any suffix pattern.
pub fn contains_any_with_prefix(haystack: &str, prefix: &str, suffixes: &[&str]) -> bool {
    haystack.contains(prefix) && contains_any(suffixes, haystack)
}
fn crockford_digit(value: char) -> Option<u128> {
    let upper = value.to_ascii_uppercase();
    let normalized = if upper == 'O' {
        '0'
    } else if upper == 'I' || upper == 'L' {
        '1'
    } else {
        upper
    };
    let byte = normalized as u8;
    CROCKFORD_BASE32_ALPHABET.iter().position(|&b| b == byte).map(|index| index as u128)
}
#[cfg(feature = "std")]
fn cross_platform_path(path: &Path) -> String {
    let displayed = path.display().to_string();
    match cfg!(windows) {
        | true => displayed.strip_prefix(r"\\?\").unwrap_or(&displayed).replace('/', "\\"),
        | false => displayed,
    }
}
/// Try to parse text as JSON or JSONC and return `true` if successful, `false` otherwise
pub fn detect_json(text: impl ToString) -> bool {
    let content = text.to_string();
    serde_json::from_str::<Value>(&content).is_ok() || parse_to_serde_value::<Value>(&content, &ParseOptions::strict_jsonc()).is_ok()
}
/// Try to parse text as XML and return `true` if successful, `false` otherwise
pub fn detect_xml(text: impl ToString) -> bool {
    let content = text.to_string();
    let trimmed = content.trim();
    match trimmed.starts_with('<') {
        | true => {
            let mut reader = quick_xml::Reader::from_str(trimmed);
            let mut buf = vec![];
            loop {
                match reader.read_event_into(&mut buf) {
                    | Ok(quick_xml::events::Event::Eof) => break true,
                    | Err(_) => break false,
                    | _ => buf.clear(),
                }
            }
        }
        | false => false,
    }
}
/// Escape a lexical form for an N-Triples string literal.
pub fn escape_ntriples_literal(value: &str) -> String {
    value
        .chars()
        .flat_map(|character| match character {
            | '\\' => "\\\\".chars().collect::<Vec<_>>(),
            | '\n' => "\\n".chars().collect(),
            | '\r' => "\\r".chars().collect(),
            | '\t' => "\\t".chars().collect(),
            | '"' => "\\\"".chars().collect(),
            | value if value.is_control() => format!("\\u{:04X}", value as u32).chars().collect(),
            | value => vec![value],
        })
        .collect()
}
/// Expand one comma-separated brace expression in a glob pattern.
///
/// # Example
/// ```rust
/// use acorn_core::util::expand_brace_glob;
///
/// let paths = expand_brace_glob("data/{raw,processed}.csv").expect("valid brace expression");
/// assert_eq!(paths, vec!["data/raw.csv", "data/processed.csv"]);
/// ```
pub fn expand_brace_glob(pattern: &str) -> Result<Vec<String>, String> {
    match (pattern.find('{'), pattern.find('}')) {
        | (None, None) => Ok(vec![pattern.to_string()]),
        | (Some(open), Some(close)) if open < close => {
            let prefix = &pattern[..open];
            let suffix = &pattern[close.saturating_add(1)..];
            let choices = pattern[open.saturating_add(1)..close].split(',').collect::<Vec<_>>();
            match choices.iter().any(|choice| choice.is_empty()) || suffix.contains(['{', '}']) {
                | true => Err(format!("Invalid brace expression in glob pattern `{pattern}`")),
                | false => Ok(choices.into_iter().map(|choice| format!("{prefix}{choice}{suffix}")).collect()),
            }
        }
        | _ => Err(format!("Invalid brace expression in glob pattern `{pattern}`")),
    }
}
/// Returns the file extension of the given file name as a string.
/// ### Note
/// > The primary benefit of this function is to get file extension without using Path or PathBuf
///
/// ### Example
/// ```rust
/// use acorn_core::util::file_extension;
///
/// let extension = file_extension("test.cff");
/// assert_eq!(extension, Some("cff".to_string()));
/// ```
pub fn file_extension<S>(value: S) -> Option<String>
where
    S: Into<String>,
{
    let filename = value.into();
    let segments = filename.split('.').filter(|x| !x.is_empty()).collect::<Vec<_>>();
    if !segments.is_empty() {
        let last_segment = segments.last().map(|value| (*value).to_string());
        let has_extension = filename.contains(".") && segments.len() > 1;
        match last_segment {
            | Some(value) => {
                let is_filename = !(value.contains("/") || value.is_empty());
                if has_extension && is_filename {
                    Some(value)
                } else {
                    None
                }
            }
            | None => None,
        }
    } else {
        None
    }
}
#[cfg(feature = "std")]
fn file_name_with_parent(path: &Path) -> String {
    let name = path.file_name().and_then(|value| value.to_str()).unwrap_or_default().to_string();
    match path.is_dir() {
        | true => name,
        | false => {
            let parent_name = path
                .parent()
                .and_then(|value| value.file_name())
                .and_then(|value| value.to_str())
                .unwrap_or_default();
            match parent_name.is_empty() {
                | true => name,
                | false => format!("{parent_name}/{name}"),
            }
        }
    }
}
/// Return fisrt key/value pair with key that matches pattern
/// ### Example
/// ```rust
/// use acorn_core::util::find_first;
///
/// let values = vec![("foo".to_string(), "bar".to_string()), ("baz".to_string(), "qux".to_string())];
/// let pattern = "ba";
/// let result = find_first(values, pattern);
/// assert_eq!(result, Some(("baz".to_string(), "qux".to_string())));
/// ```
pub fn find_first(values: Vec<(String, String)>, pattern: &str) -> Option<(String, String)> {
    let results = values
        .clone()
        .into_iter()
        .filter(|x| !x.1.is_empty())
        .find(|(key, _)| key.starts_with(pattern));
    match results {
        | Some(value) => Some(value),
        | None => None,
    }
}
/// Formats a number of bytes into a human-readable string with appropriate units (B, KB, MB, GB, TB)
pub fn format_bytes(bytes: u64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let (size, index) = successors(Some((bytes as f64, 0usize)), |(size, index)| {
        if *size >= 1024.0 && *index < units.len().saturating_sub(1) {
            Some((size / 1024.0, index.saturating_add(1)))
        } else {
            None
        }
    })
    .last()
    .unwrap_or((bytes as f64, 0));
    if index == 0 {
        format!("{} {}", bytes, units.get(index).unwrap_or(&""))
    } else {
        format!("{:.2} {}", size, units.get(index).unwrap_or(&""))
    }
}
/// Split content into its front matter, the front matter's format, and the body.
///
/// `---` delimits YAML and `+++` delimits TOML (e.g., Markdown, Dotprompt). The opening delimiter must be the first line,
/// after an optional byte order mark and blank lines, and the closing delimiter must be on its own line.
/// Empty front matter counts as none. Without front matter, the body is the trimmed content.
/// ### Example
/// ```rust
/// use acorn_core::util::{frontmatter_and_body, MimeType};
///
/// let (front_matter, body) = frontmatter_and_body("+++\ntitle = \"ACORN\"\n+++\nBody");
/// assert_eq!(front_matter, Some((MimeType::Toml, "title = \"ACORN\"".to_string())));
/// assert_eq!(body, "Body");
/// ```
pub fn frontmatter_and_body<S>(value: S) -> (Option<(MimeType, String)>, String)
where
    S: AsRef<str>,
{
    let content = value.as_ref();
    let (yaml, yaml_body) = split_markdown_content(content, MimeType::YAML_FRONTMATTER_DELIMITER);
    match yaml {
        | Some(front_matter) => (Some((MimeType::Yaml, front_matter)), yaml_body),
        | None => match split_markdown_content(content, MimeType::TOML_FRONTMATTER_DELIMITER) {
            | (Some(front_matter), body) => (Some((MimeType::Toml, front_matter)), body),
            | (None, _) => (None, yaml_body),
        },
    }
}
fn is_research_activity_markdown(content: &str) -> bool {
    frontmatter_and_body(content).0.is_some_and(|(format, frontmatter)| {
        format.decode_frontmatter(&frontmatter).ok().is_some_and(|value| match value {
            | Value::Object(fields) => {
                fields.get("schema").and_then(Value::as_str) == Some("acorn/research-activity") || is_research_activity_value(&fields)
            }
            | _ => false,
        })
    })
}
fn is_research_activity_toml(content: &str) -> bool {
    decode_toml_value(content).ok().is_some_and(|value| match value {
        | Value::Object(fields) => is_research_activity_value(&fields),
        | _ => false,
    })
}
fn is_research_activity_value(fields: &serde_json::Map<String, Value>) -> bool {
    ["contact", "meta", "sections", "title"]
        .iter()
        .filter(|field| fields.contains_key(**field))
        .count()
        >= 2
}
fn is_research_activity_yaml(content: &str) -> bool {
    serde_norway::from_str::<Value>(content).ok().is_some_and(|value| match value {
        | Value::Object(fields) => is_research_activity_value(&fields),
        | _ => false,
    })
}
fn is_research_activity_zon(content: &str) -> bool {
    ["contact", "meta", "sections", "title"]
        .iter()
        .filter(|field| {
            content.lines().any(|line| {
                line.trim_start().strip_prefix(**field).is_some_and(|suffix| match suffix.chars().next() {
                    | Some('{') => suffix.ends_with('}'),
                    | Some(':') => suffix.get(1..).is_some_and(|value| !value.is_empty() && value.trim_start() == value),
                    | _ => false,
                })
            })
        })
        .count()
        >= 2
}
#[cfg(feature = "std")]
fn is_rhai_source(bytes: &[u8]) -> bool {
    from_utf8(bytes)
        .ok()
        .filter(|source| source.len() <= MAX_EXEC_BYTES)
        .is_some_and(|source| {
            let headers = source.lines().filter(|line| line.trim_start().starts_with(EXEC_HEADER_PREFIX));
            let header = headers.clone().next().map(str::trim);
            let one_header = headers.count() == 1;
            let first = source.lines().find(|line| !line.trim().is_empty()).map(str::trim);
            let valid_version = SemanticVersion::extract(source, EXEC_HEADER_PREFIX).is_some();
            one_header && first == header && valid_version
        })
}
#[doc(hidden)]
pub fn is_uri_or_path_portable(value: &str) -> bool {
    value.starts_with('/') || value.starts_with("./") || value.starts_with("../") || UriRef::parse(value).is_ok_and(|uri| uri.scheme().is_some())
}
/// Merge two string collections, preserving first-seen order and removing duplicates
/// ## Note
/// Values are trimmed before comparison and output. Empty or whitespace-only values are skipped.
pub fn merge<A, B, S, T>(a: A, b: Option<B>) -> Vec<String>
where
    A: IntoIterator<Item = S>,
    B: IntoIterator<Item = T>,
    S: AsRef<str>,
    T: AsRef<str>,
{
    let mut seen = HashSet::new();
    a.into_iter()
        .map(|value| value.as_ref().trim().to_string())
        .chain(b.into_iter().flatten().map(|value| value.as_ref().trim().to_string()))
        .filter(|value| !value.is_empty() && seen.insert(value.clone()))
        .collect()
}
/// Merge two sequences into sorted unique values
pub fn merge_unique<T: Ord>(left: impl IntoIterator<Item = T>, right: impl IntoIterator<Item = T>) -> Vec<T> {
    left.into_iter().chain(right).collect::<BTreeSet<_>>().into_iter().collect()
}
/// Merge two sequences in first-seen order using a caller-defined equality predicate.
pub fn merge_unique_by<T>(left: impl IntoIterator<Item = T>, right: impl IntoIterator<Item = T>, equal: impl Fn(&T, &T) -> bool) -> Vec<T> {
    left.into_iter()
        .chain(right)
        .fold(Vec::new(), |values, value| match values.iter().any(|existing| equal(existing, &value)) {
            | true => values,
            | false => values.into_iter().chain(once(value)).collect(),
        })
}
/// Mask bearer tokens, credential assignments, and URL user info, queries, and fragments in free-form text.
///
/// Quoted JSON keys are masked as well, including in JSON that is cut off, malformed or escaped inside a string.
///
/// This uses only allocation-backed utilities, so callers can redact diagnostics without host services.
pub fn redact_sensitive_text(value: &str) -> String {
    let masked = [
        (
            r#"(?is)(\\*"[^"\\]*(?:api[_-]?key|authorization|cookie|password|private[_-]?key|secret|token)\\*"\s*:\s*)(?:[\[{].*|\\+"[^"]*"?|"(?:[^"\\]|\\.?)*"?|[^\s,}\]"]+)"#,
            r#"${1}"[REDACTED]""#,
        ),
        (r"(?i)\b(Bearer\s+)\S+", "${1}[REDACTED]"),
        (
            r"(?i)\b((?:api[_-]?key|access[_-]?token|password|secret|token)\s*[:=]\s*)[^\s&,;]+",
            "${1}[REDACTED]",
        ),
    ]
    .into_iter()
    .fold(value.to_string(), |text, (pattern, replacement)| match Regex::new(pattern) {
        | Ok(pattern) => pattern.replace_all(&text, replacement).into_owned(),
        | Err(_) => "[REDACTED]".to_string(),
    });
    match Regex::new(r#"(?i)https?://[^\s<>"']+"#) {
        | Ok(pattern) => {
            let redacted = pattern.replace_all(&masked, |captures: &Captures<'_>| {
                captures.get(0).map_or(String::new(), |matched| redact_url_fragment(matched.as_str()))
            });
            redacted.into_owned()
        }
        | Err(_) => "[REDACTED]".to_string(),
    }
}
fn redact_url_fragment(value: &str) -> String {
    let bounded = value.split(['?', '#']).next().unwrap_or_default();
    match bounded.split_once("://") {
        | Some((scheme, rest)) => {
            let boundary = rest.find('/').unwrap_or(rest.len());
            let (authority, path) = rest.split_at(boundary);
            let bare_authority = authority.rsplit_once('@').map_or(authority, |(_, safe)| safe);
            format!("{scheme}://{bare_authority}{path}")
        }
        | None => bounded.to_string(),
    }
}
/// Helper function to create a lookup dictionary for regex captures
/// ### Note
/// > This function is sensitive to "un-named" regex groups (e.g. the parentheses around `\d{4}` in `(?<year>(\d{4}))`).
/// > For best functionality, avoid creating such groups by omitting unnecessary parentheses.
/// ### Example
/// ```rust
/// use acorn_core::util::regex_capture_lookup;
/// let lookup = regex_capture_lookup(
///     r"(?P<year>\d{4})-(?P<month>\d{2})-(?P<day>\d{2})",
///     "2023-06-30",
///     vec!["year", "month", "day"]
/// );
/// assert_eq!(lookup["year"], "2023");
/// assert_eq!(lookup["month"], "06");
/// assert_eq!(lookup["day"], "30");
/// ```
pub fn regex_capture_lookup<S>(pattern: S, text: S, groups: Vec<S>) -> HashMap<S, String>
where
    S: Into<String> + AsRef<str> + Clone + core::cmp::Eq + core::hash::Hash,
{
    match Regex::new(pattern.as_ref()) {
        | Ok(re) => regex_captures(&re, text.as_ref(), groups),
        | Err(_) => HashMap::new(),
    }
}
/// Create a lookup dictionary for the last capture of an already compiled regex
///
/// Prefer this over [`regex_capture_lookup`] on hot paths so the pattern is compiled once.
/// ### Example
/// ```rust
/// use acorn_core::util::regex_captures;
/// use fancy_regex::Regex;
/// let re = Regex::new(r"(?P<year>\d{4})-(?P<month>\d{2})").unwrap();
/// let lookup = regex_captures(&re, "2023-06", vec!["year", "month"]);
/// assert_eq!(lookup["year"], "2023");
/// assert_eq!(lookup["month"], "06");
/// ```
pub fn regex_captures<S>(re: &Regex, text: &str, groups: Vec<S>) -> HashMap<S, String>
where
    S: Clone + core::cmp::Eq + core::hash::Hash,
{
    re.captures_iter(text)
        .last()
        .and_then(Result::ok)
        .map(|captures| {
            captures
                .iter()
                .skip(1)
                .enumerate()
                .filter_map(|(index, data)| data.and_then(|results| groups.get(index).cloned().map(|key| (key, results.as_str().to_string()))))
                .collect::<HashMap<S, String>>()
        })
        .unwrap_or_default()
}
/// Invert a regex pattern using negative lookahead so matches become exclusions.
pub fn regex_inverse(pattern: impl AsRef<str>) -> String {
    format!("^(?!.*(?:{})).*$", pattern.as_ref())
}
/// Combine a list of regex patterns into a single alternation regex string.
pub fn regex_join(patterns: &[String]) -> Option<String> {
    let groups = patterns
        .iter()
        .filter(|pattern| !pattern.is_empty())
        .map(|pattern| format!("(?:{pattern})"))
        .collect::<Vec<String>>();
    match groups.is_empty() {
        | true => None,
        | false => Some(groups.join("|")),
    }
}
/// Attempt to convert a safe regex pattern to a glob pattern.
///
/// Returns `Some(glob)` if the regex is simple enough for safe conversion, `None` otherwise.
///
/// Handles common model filter patterns:
/// - `\\.gguf$` → `*.gguf`
/// - `Q4_K_M.*\\.gguf$` → `*Q4_K_M*.gguf`
/// - `gguf$` → `*gguf`
/// - `tiny\\.gguf` → `*tiny.gguf*`
pub fn regex_to_glob(pattern: impl AsRef<str>) -> Option<String> {
    let mut bytes = pattern.as_ref().as_bytes().iter().peekable();
    let mut glob = String::new();
    let mut ok = true;
    let mut anchored_start = false;
    let mut anchored_end = false;
    if bytes.peek() == Some(&&b'^') {
        anchored_start = true;
        bytes.next();
    }
    while let Some(&byte) = bytes.next() {
        match byte {
            | b'\\' => match bytes.next() {
                | Some(&b'.') => glob.push('.'),
                | Some(b'd' | b'D' | b'w' | b'W' | b's' | b'S' | b'b' | b'B') | None => ok = false,
                | Some(&other) => glob.push(other as char),
            },
            | b'.' if bytes.peek() == Some(&&b'*') => {
                bytes.next();
                glob.push('*');
            }
            | b'.' if bytes.peek() == Some(&&b'+') => {
                bytes.next();
                glob.push('?');
                glob.push('*');
            }
            | b'.' | b'?' | b'+' | b'[' | b'(' | b'|' | b'{' => ok = false,
            | b'$' if bytes.peek().is_some() => ok = false,
            | b'$' => anchored_end = true,
            | other => glob.push(other as char),
        }
    }
    if ok && !glob.is_empty() {
        if !anchored_start {
            glob.insert(0, '*');
        }
        if !anchored_end {
            glob.push('*');
        }
        Some(glob)
    } else {
        None
    }
}
/// Split a delimited list value into its trimmed, non-empty entries.
///
/// ### Example
/// ```rust
/// use acorn_core::util::split_list;
///
/// assert_eq!(split_list(" a, b \n c "), ["a", "b", "c"]);
/// ```
pub fn split_list(value: impl AsRef<str>) -> Vec<String> {
    value
        .as_ref()
        .split([',', '\n', '\r', ' ', '\t'])
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(String::from)
        .collect()
}
fn split_markdown_content(content: &str, delimiter: &str) -> (Option<String>, String) {
    let fence = fancy_regex::escape(delimiter);
    let pattern = format!(r"(?sm)\A\x{{FEFF}}?(?:[ \t]*\r?\n)*{fence}[ \t]*\r?\n\s*(?<frontmatter>.*?)\s*^{fence}[ \t]*\r?$\s*(?<body>.*)");
    let lookup = regex_capture_lookup(pattern.as_str(), content, vec!["frontmatter", "body"]);
    (
        lookup.get("frontmatter").cloned().filter(|s| !s.is_empty()),
        lookup.get("body").cloned().unwrap_or_else(|| content.trim().to_string()),
    )
}
/// Remove duplicate values while retaining their first-occurrence order.
pub fn stable_deduplicate<T>(values: impl IntoIterator<Item = T>) -> Vec<T>
where
    T: Clone + Ord,
{
    values
        .into_iter()
        .fold((BTreeSet::new(), Vec::new()), |(mut seen, mut unique), value| {
            if seen.insert(value.clone()) {
                unique.push(value);
            }
            (seen, unique)
        })
        .1
}
/// Returns "s" if the given value is not 1, otherwise returns an empty string.
/// ### Example
/// ```rust
/// use acorn_core::util::suffix;
///
/// assert_eq!(suffix(1_usize), "");
/// assert_eq!(suffix(2_usize), "s");
/// assert_eq!(suffix(1_u64), "");
/// assert_eq!(suffix(5_u64), "s");
/// ```
pub fn suffix<T>(value: T) -> String
where
    T: PartialEq + From<u8>,
{
    (if value == T::from(1) { "" } else { "s" }).to_string()
}
#[cfg(feature = "std")]
fn to_absolute_path(path: &Path) -> String {
    let result = canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let displayed = result.display().to_string();
    match cfg!(windows) {
        | true => displayed.strip_prefix(r"\\?\").unwrap_or(&displayed).to_string(),
        | false => displayed,
    }
}
/// Normalize a string to lowercase ASCII alphanumeric characters
pub fn to_ascii_alphanumeric(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase()
}
/// Format a timestamp as RFC 3339 with an explicit UTC offset
pub fn to_rfc3339(value: Timestamp) -> String {
    value.display_with_offset(Offset::UTC).to_string()
}
/// Convert a vector of string slices to a vector of strings
pub fn to_string(values: Vec<&str>) -> Vec<String> {
    values.iter().map(|s| s.to_string()).collect()
}

#[cfg(test)]
mod tests;
