//! Bounded native artifact preparation through the fixed ACORN companion.
use super::{command, private_directory, verify};
use crate::fs::TempDir;
#[cfg(feature = "selected-folder")]
use crate::fs::{BinaryFolder, SafePath};
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use acorn_core::util::MimeType;
use acorn_schema::{
    standard::rads::{ResearchActivity, ResearchActivityMetadata},
    standard::Standard,
    ImageObject, MediaObject, OneOrMany,
};
use core::time::Duration;
use data_encoding::BASE64;
use serde::Deserialize;
use serde_json::json;
use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};
use url::Url;

/// Maximum retained export artifact size.
pub const MAX_ARTIFACT_BYTES: usize = 16 * 1024 * 1024;
/// Supported activity and updates layouts.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum ExportTarget {
    /// Research activity fact sheet.
    FactSheet,
    /// Since-filtered logbook updates.
    Updates,
}
/// Native-owned export retained until an explicit Save dialog.
pub struct Artifact {
    /// Bounded artifact contents.
    pub bytes: Vec<u8>,
    /// Safe suggested filename, without path authority.
    pub name: String,
    /// Bounded, path-redacted conversion diagnostics when a projection is performed.
    pub report: Option<String>,
}
/// A source-bound raster snapshot for document rendering.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportImage {
    /// Canonical PNG, JPEG or WebP base64 data URL, bounded before decoding.
    pub data_url: String,
    /// Exact authored reference used to bind this image to its activity.
    pub reference: String,
}
/// Explicit, bounded content and export options; paths never enter this request.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportRequest {
    /// Generate a modeled standard schema instead of exporting source content.
    #[serde(default)]
    pub schema: Option<Standard>,
    /// Selected research activity snapshot.
    pub content: String,
    /// Request a native folder picker instead of caller-supplied source snapshots.
    #[serde(default)]
    pub folder: bool,
    /// Loaded authored image supplied as bytes, never a native path.
    #[serde(default)]
    pub image: Option<ExportImage>,
    /// Requested artifact format.
    #[serde(default = "default_format")]
    pub format: MimeType,
    /// Allowlisted metadata extension.
    pub source_format: MimeType,
    /// Requested document layout.
    pub target: ExportTarget,
    /// Inclusive RFC3339 cutoff for updates.
    pub since: Option<String>,
    /// Exclusive RFC3339 upper bound for combined PDF logbook reports.
    #[serde(default)]
    pub through: Option<String>,
    /// Include full timestamps in updates.
    pub full_timestamp: bool,
    /// Include ASPECT chart labels.
    pub show_aspect_labels: bool,
    /// Include ASPECT chart scores.
    pub show_aspect_scores: bool,
    /// Reviewed research activities for one combined PowerPoint or PDF updates report; empty for selected-source exports.
    #[serde(default)]
    pub sources: Vec<ExportSource>,
}
/// One content-only activity in a combined report.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportSource {
    /// Validated JSON research activity content.
    pub content: String,
    /// Loaded authored image for this activity only.
    #[serde(default)]
    pub image: Option<ExportImage>,
}
impl Artifact {
    fn collect_generated(output: &Path, format: &MimeType) -> Result<Artifact, String> {
        fs::read_dir(output)
            .map_err(|_| "Cannot inspect generated artifacts".to_string())
            .and_then(|entries| {
                entries
                    .take(129)
                    .map(|entry| {
                        entry.map_err(|_| "Cannot inspect generated artifact".to_string()).and_then(|entry| {
                            entry
                                .file_type()
                                .map_err(|_| "Cannot inspect generated artifact type".to_string())
                                .and_then(|kind| {
                                    if !kind.is_file() {
                                        Err("Export contains unsupported nested or linked artifacts".into())
                                    } else {
                                        Ok(entry.path())
                                    }
                                })
                        })
                    })
                    .collect::<Result<Vec<_>, String>>()
            })
            .and_then(|entries| {
                let files = entries
                    .iter()
                    .filter(|path| path.extension().is_some_and(|extension| extension == format.file_type().as_str()))
                    .collect::<Vec<_>>();
                match files.as_slice() {
                    | [path] if entries.len() <= 128 => Self::read(path, format),
                    | _ => Err("Expected exactly one artifact from the selected research activity".into()),
                }
            })
    }
    /// Prepare an artifact without exposing native paths or bytes to the webview.
    ///
    /// The native backend owns all executable paths. Offline mode prevents renderer installation.
    pub fn prepare(
        companion: &Path,
        digest: &str,
        renderer: Option<&Path>,
        reference: Option<&[u8]>,
        request: &ExportRequest,
        cancellation: CancellationToken,
    ) -> Result<Artifact, String> {
        match request.schema {
            | Some(standard) => request.validate().and_then(|()| {
                if renderer.is_some() || reference.is_some() {
                    Err("Schema export cannot use a renderer or reference deck".into())
                } else {
                    Self::prepare_schema(companion, digest, standard, &request.format, cancellation)
                }
            }),
            | None => Self::prepare_document(companion, digest, renderer, reference, request, cancellation),
        }
    }
    /// Prepare a complete selected-folder BagIt ZIP in a private workspace.
    ///
    /// Reject partial snapshots, including unreadable files and traversal limits.
    #[cfg(feature = "selected-folder")]
    pub fn prepare_bag(
        companion: &Path,
        digest: &str,
        folder: &crate::fs::BinaryFolder,
        cancellation: CancellationToken,
    ) -> Result<Artifact, String> {
        verify(companion, digest, cancellation.clone()).and_then(|_| {
                TempDir::create("acorn-bag-export")
                    .map_err(|_| "Cannot create private export workspace".to_string())
                    .and_then(|directory| {
                        let source = directory.path().join("input");
                        let output = directory.path().join("acorn-bag.zip");
                        private_directory(directory.path())
                            .and_then(|()| {
                                fs::create_dir(&source)
                                    .and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                                    .and_then(|()| fs::write(directory.path().join(".env"), ""))
                                    .map_err(|_| "Cannot stage export workspace".to_string())
                            })
                            .and_then(|()| {
                                folder.stage_complete(&source).map_err(|_| "Cannot prepare a complete archive: select 1–500 readable regular files, at most 2 MiB each and 32 MiB total, without links or excluded entries.".to_string())
                            })
                            .and_then(|()| {
                                let options = ExecutionOptions::new()
                                    .with_cancellation(cancellation)
                                    .with_capture_limits(CaptureLimits::new(Some(64 * 1024), Some(2048)))
                                    .with_timeout(Duration::from_secs(120));
                                command(companion, None)
                                    .args(["--quiet", "--offline", "--no-local-database", "--no-clear-cache", "export"])
                                    .arg(&source)
                                    .args(["--format", "bag", "--archive-format", "zip", "--output"])
                                    .arg(&output)
                                    .current_dir(directory.path())
                                    .env("TMPDIR", directory.path())
                                    .env("TMP", directory.path())
                                    .env("TEMP", directory.path())
                                    .checked_execute(&options)
                                    .map_err(|_| "BagIt preparation failed, timed out or was cancelled".to_string())
                                    .and_then(|_| Self::read(&output, &MimeType::Zip))
                                    .map(|artifact| Artifact {
                                        name: "acorn-bag.zip".into(),
                                        ..artifact
                                    })
                            })
                    })
            })
    }
    fn prepare_document(
        companion: &Path,
        digest: &str,
        renderer: Option<&Path>,
        reference: Option<&[u8]>,
        request: &ExportRequest,
        cancellation: CancellationToken,
    ) -> Result<Artifact, String> {
        (if request.folder { Err("Capture the selected folder before preparing its report".to_string()) } else { request.validate() }).and_then(|()| {
        if request.format == MimeType::Powerpoint && !reference.is_some_and(|bytes| bytes.len() <= MAX_ARTIFACT_BYTES && bytes.starts_with(b"PK\x03\x04")) {
            Err("Select a PowerPoint reference deck of at most 16 MiB".into())
        } else if request.format != MimeType::Powerpoint && reference.is_some() {
            Err("Reference decks apply only to PowerPoint".into())
        } else {Ok(())}
    }).and_then(|()| {
        if request.format != MimeType::Pdf || renderer.is_some_and(Path::is_file) { Ok(()) } else { Err("Install Chrome or Chromium before preparing PDF exports".into()) }
    }).and_then(|()| verify(companion, digest, cancellation.clone())).and_then(|_| {
        TempDir::create("acorn-export").map_err(|_| "Cannot create private export workspace".to_string()).and_then(|directory| {
            let output = directory.path().join("output");
            let combined = !request.sources.is_empty();
            let combined_pdf = combined && request.format == MimeType::Pdf && request.target == ExportTarget::Updates;
            let source = if combined { directory.path().join("activities") } else { directory.path().join(format!("input.{}", request.source_format.file_type())) };
            private_directory(directory.path()).and_then(|()| {
                fs::create_dir(&output).and_then(|()| {
                    if combined {
                        fs::create_dir(&source).and_then(|()| request.sources.iter().enumerate().try_for_each(|(index, item)| {
                            let project = source.join(format!("activity-{index:03}"));
                            fs::create_dir(&project).and_then(|()| stage_source(&project.join("project.json"), &item.content, item.image.as_ref()))
                        }))
                    } else { stage_source(&source, &request.content, request.image.as_ref()) }
                })
                    .and_then(|()| if combined_pdf { report_configuration(&source, request.sources.len()) } else { Ok("{}".into()) })
                    .and_then(|configuration| fs::write(directory.path().join(".acorn.json"), configuration))
                    .and_then(|()| fs::write(directory.path().join(".env"), ""))
                    .map_err(|_| "Cannot stage selected export content".to_string())
            }).and_then(|()| {
                match reference {
                    | Some(bytes) => fs::write(directory.path().join("reference.pptx"),bytes).map_err(|_| "Cannot stage reference deck".to_string()),
                    | None => Ok(()),
                }
            }).and_then(|()| {
                let linked_data = matches!(request.format, MimeType::LdJson | MimeType::RdfXml | MimeType::Turtle);
                let arguments: &[&str] = if linked_data { &["--offline", "--no-local-database", "--no-clear-cache"] } else { &["--quiet", "--offline", "--no-local-database", "--no-clear-cache"] };
                let base = command(companion, None).args(arguments.iter().copied());
                let spec = if combined_pdf {
                    base.args(["report", "--dry-run", "--format", "pdf", "--root"]).arg(&source)
                        .arg("--config").arg(directory.path().join(".acorn.json"))
                } else {
                    base.arg("export").arg(&source).args(["--format", request.format.metadata_format_key(), "--standard", "rads"])
                        .arg("--target").arg(match request.target {ExportTarget::FactSheet => "fact-sheet", ExportTarget::Updates => "updates"})
                };
                let spec = spec.arg("--output").arg(&output).current_dir(directory.path()).env("NO_COLOR", "1").env("TMPDIR", directory.path()).env("TMP", directory.path()).env("TEMP", directory.path());
                let spec = if combined {spec.arg("--combine")} else {spec};
                let spec = if linked_data {spec.args(["--from", "rads", "--to", "dcmi"])} else {spec};
                let spec = match renderer.filter(|_| request.format == MimeType::Pdf) {Some(renderer) => spec.arg("--chrome-path").arg(renderer), None => spec};
                let spec = if request.format == MimeType::Powerpoint {spec.arg("--reference").arg(directory.path().join("reference.pptx"))} else {spec};
                let spec = match &request.since { Some(since) => spec.arg(if combined_pdf {"--from"} else {"--since"}).arg(since), None => spec };
                let spec = match &request.through { Some(through) => spec.arg("--through").arg(through), None => spec };
                let spec = if request.full_timestamp {spec.arg("--full-timestamp")} else {spec};
                let spec = if request.show_aspect_labels {spec.arg("--show-aspect-labels")} else {spec};
                let spec = if request.show_aspect_scores {spec.arg("--show-aspect-scores")} else {spec};
                let options = ExecutionOptions::new().with_cancellation(cancellation)
                    .with_capture_limits(CaptureLimits::new(Some(64 * 1024), Some(2048)))
                    .with_timeout(Duration::from_secs(120));
                spec.checked_execute(&options).map_err(|_| "Export preparation failed, timed out or was cancelled. Check the research activity, format, cutoff, renderer and media. Selected-text exports do not include sibling image files.".to_string())
                    .and_then(|result| {
                        if [result.stdout(), result.stderr()].iter().any(|capture| capture.truncated_bytes() > 0 || capture.truncated_lines() > 0) {
                            Err("Export diagnostics exceeded the report limit; no artifact was retained".into())
                        } else {
                            let artifact = match (request.target, &request.format) {
                                | (_, MimeType::Pdf | MimeType::Powerpoint | MimeType::LdJson | MimeType::RdfXml | MimeType::Turtle) | (ExportTarget::Updates, _) => Self::collect_generated(&output, &request.format),
                                | (_, MimeType::Cff) => Self::read(&directory.path().join("CITATION.cff"), &request.format),
                                | _ => Self::read(&source.with_extension(request.format.file_type()), &request.format),
                            };
                            artifact.map(|artifact| {
                                let report = linked_data.then(|| {
                                    let canonical = directory.path().canonicalize().unwrap_or_else(|_| directory.path().to_path_buf());
                                    format!("{}\n{}", String::from_utf8_lossy(result.stdout().bytes()), String::from_utf8_lossy(result.stderr().bytes()))
                                        .replace(canonical.to_string_lossy().as_ref(), "<export>")
                                        .replace(directory.path().to_string_lossy().as_ref(), "<export>")
                                        .trim().to_owned()
                                });
                                let report = if combined { Some(if combined_pdf { format!("Combined logbook updates for {} reviewed activities from {} through exclusive end {}. Global entries appear on the title page; activities without updates are omitted. No publication was performed.", request.sources.len(), request.since.as_ref().map_or_else(|| "the beginning of recorded history".to_string(), |since| format!("inclusive start {since}")), request.through.as_deref().unwrap_or_default()) } else { format!("Combined {} reviewed research activities into one {} document.", request.sources.len(), if request.format == MimeType::Pdf {"PDF"} else {"PowerPoint"}) }) } else { report };
                                Artifact { report, ..artifact }
                            })
                        }
                    })
            })
        })
    })
    }
    fn prepare_schema(
        companion: &Path,
        digest: &str,
        standard: Standard,
        format: &MimeType,
        cancellation: CancellationToken,
    ) -> Result<Artifact, String> {
        verify(companion, digest, cancellation.clone())
            .and_then(|_| TempDir::create("acorn-schema-export").map_err(|_| "Cannot isolate schema export".to_string()))
            .and_then(|directory| {
                private_directory(directory.path())
                    .and_then(|()| {
                        fs::write(directory.path().join(".env"), "")
                            .and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                            .map_err(|_| "Cannot prepare schema export".to_string())
                    })
                    .and_then(|()| {
                        command(companion, None)
                            .args([
                                "--quiet",
                                "--offline",
                                "--no-local-database",
                                "--no-clear-cache",
                                "export",
                                "--schema",
                                "--standard",
                            ])
                            .arg(if standard == Standard::CitationFileFormat {
                                "cff".to_string()
                            } else {
                                standard.to_string()
                            })
                            .args(["--format", format.metadata_format_key()])
                            .current_dir(directory.path())
                            .env("NO_COLOR", "1")
                            .checked_execute(
                                &ExecutionOptions::new()
                                    .with_cancellation(cancellation)
                                    .with_timeout(Duration::from_secs(120))
                                    .with_capture_limits(CaptureLimits::new(Some(MAX_ARTIFACT_BYTES), Some(100_000))),
                            )
                            .map_err(|_| "Schema export failed, timed out or was cancelled".to_string())
                    })
                    .and_then(|output| {
                        let invalid_companion_output = output.stdout().bytes().is_empty()
                            || [output.stdout(), output.stderr()]
                                .iter()
                                .any(|capture| capture.truncated_bytes() > 0 || capture.truncated_lines() > 0);
                        if invalid_companion_output {
                            Err("Generated schema is empty or exceeds the artifact limit".into())
                        } else {
                            core::str::from_utf8(output.stdout().bytes())
                                .map_err(|_| "Generated schema is not UTF-8".to_string())
                                .map(|_| Artifact {
                                    bytes: output.stdout().bytes().to_vec(),
                                    name: format!("{}-schema.{}", standard, format.file_type()),
                                    report: Some(format!(
                                        "Generated {standard} schema from the verified companion. No workspace source was read."
                                    )),
                                })
                        }
                    })
            })
    }
    fn read(path: &Path, format: &MimeType) -> Result<Artifact, String> {
        fs::symlink_metadata(path)
            .map_err(|_| "Cannot inspect generated artifact".to_string())
            .and_then(|metadata| {
                if metadata.file_type().is_file() {
                    Ok(())
                } else {
                    Err("Linked or non-file artifacts are unsupported".into())
                }
            })
            .and_then(|()| fs::File::open(path).map_err(|_| "Cannot read generated artifact".to_string()))
            .and_then(|file| {
                let mut bytes = Vec::new();
                file.take((MAX_ARTIFACT_BYTES as u64).saturating_add(1))
                    .read_to_end(&mut bytes)
                    .map_err(|_| "Cannot read generated artifact".to_string())
                    .and_then(|_| {
                        let invalid_text_artifact = ![MimeType::Pdf, MimeType::Docx, MimeType::Powerpoint, MimeType::Zip].contains(format)
                            && core::str::from_utf8(&bytes).is_err();
                        if bytes.len() > MAX_ARTIFACT_BYTES {
                            Err("Generated artifact exceeds 16 MiB".into())
                        } else if bytes.is_empty() {
                            Err("Generated artifact is empty".into())
                        } else if *format == MimeType::Pdf && !bytes.starts_with(b"%PDF-") {
                            Err("Renderer did not produce a PDF".into())
                        } else if matches!(format, MimeType::Docx | MimeType::Powerpoint | MimeType::Zip) && !bytes.starts_with(b"PK\x03\x04") {
                            Err("Export did not produce a ZIP archive".into())
                        } else if invalid_text_artifact {
                            Err("Text export is not UTF-8".into())
                        } else {
                            Ok(Artifact {
                                bytes,
                                name: format!("acorn-export.{}", format.file_type()),
                                report: None,
                            })
                        }
                    })
            })
    }
}
impl ExportImage {
    fn decode(&self) -> Result<(MimeType, Vec<u8>), String> {
        if self.reference.is_empty() || self.reference.len() > 4096 || self.data_url.len() > 3 * 1024 * 1024 {
            Err("Document images require a bounded authored reference and at most 2 MiB of image bytes".into())
        } else {
            [MimeType::Jpeg, MimeType::Png, MimeType::Webp]
                .into_iter()
                .find_map(|mime| {
                    self.data_url.strip_prefix(&format!("data:{mime};base64,")).and_then(|payload| {
                        BASE64
                            .decode(payload.as_bytes())
                            .ok()
                            .filter(|bytes| {
                                !bytes.is_empty() && bytes.len() <= 2 * 1024 * 1024 && mime.signature(bytes) && BASE64.encode(bytes) == payload
                            })
                            .map(|bytes| (mime, bytes))
                    })
                })
                .ok_or_else(|| "Use a loaded PNG, JPEG or WebP image of at most 2 MiB".into())
        }
    }
    fn prepare(&self, content: &str) -> Result<(String, Vec<u8>, String), String> {
        self.decode().and_then(|(mime, bytes)| {
            eserde::json::from_str::<ResearchActivity>(content)
                .map_err(|_| "Loaded image exports require a valid JSON research activity".to_string())
                .and_then(|activity| {
                    if activity.authored_image_url().as_deref() != Some(self.reference.as_str()) {
                        Err("The loaded image no longer matches the activity's authored image reference".into())
                    } else {
                        let filename = format!("document-image.{}", mime.file_type());
                        let media = activity.meta.media.as_ref().map(|media| {
                            OneOrMany::Many(
                                media
                                    .iter()
                                    .cloned()
                                    .map(|item| match item {
                                        | MediaObject::Image(image) if image.content_url.as_ref().is_some_and(|url| url.trim() == self.reference) => {
                                            MediaObject::Image(ImageObject {
                                                content_url: Some(filename.clone()),
                                                ..image
                                            })
                                        }
                                        | item => item,
                                    })
                                    .collect(),
                            )
                        });
                        let activity = ResearchActivity {
                            meta: ResearchActivityMetadata { media, ..activity.meta },
                            ..activity
                        };
                        serde_json::to_string(&activity)
                            .map(|content| (filename, bytes, content))
                            .map_err(|_| "Cannot prepare the activity image snapshot".to_string())
                    }
                })
        })
    }
}
impl ExportRequest {
    /// Capture JSON activities and confined raster references from a complete native folder snapshot.
    #[cfg(feature = "selected-folder")]
    pub fn capture_folder(self, folder: &BinaryFolder) -> Result<(Self, Vec<String>), String> {
        self.validate().and_then(|()| {
            let bytes = folder.files.iter().fold(0usize, |total, (_, bytes)| total.saturating_add(bytes.len()));

            let invalid_folder_snapshot = !self.folder
                || folder.skipped != 0
                || folder.files.is_empty()
                || folder.files.len() > 500
                || bytes > 32 * 1024 * 1024
                || folder.files.iter().any(|(_, bytes)| bytes.len() > 2 * 1024 * 1024);
            if invalid_folder_snapshot {
                Err("Select a complete folder of at most 500 files, 2 MiB each and 32 MiB total, without links or unreadable entries".into())
            } else {
                folder
                    .files
                    .iter()
                    .filter(|(name, _)| {
                        Path::new(name)
                            .extension()
                            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
                    })
                    .map(|(name, bytes)| {
                        SafePath::new(name)
                            .map_err(|_| "Unsafe activity filename".to_string())
                            .and_then(|_| core::str::from_utf8(bytes).map_err(|_| format!("Activity JSON is not UTF-8: {name}")))
                            .and_then(|content| {
                                eserde::json::from_str::<ResearchActivity>(content)
                                    .map_err(|_| format!("Every JSON file must be a research activity; check {name}"))
                                    .and_then(|activity| {
                                        let image = if self.target == ExportTarget::FactSheet {
                                            activity
                                                .authored_image_url()
                                                .map(|reference| folder_image(folder, name, &reference))
                                                .transpose()
                                        } else {
                                            Ok(None)
                                        };
                                        image.map(|image| {
                                            (
                                                name.clone(),
                                                ExportSource {
                                                    content: content.to_owned(),
                                                    image,
                                                },
                                            )
                                        })
                                    })
                            })
                    })
                    .collect::<Result<Vec<_>, String>>()
                    .and_then(|entries| {
                        if entries.is_empty() {
                            Err("The selected folder contains no research activity JSON files".into())
                        } else {
                            let (names, sources) = entries.into_iter().unzip();
                            let request = Self {
                                folder: false,
                                sources,
                                ..self
                            };
                            request.validate().map(|()| (request, names))
                        }
                    })
            }
        })
    }
    /// Check source and option bounds before any native work.
    pub fn validate(&self) -> Result<(), String> {
        match self.schema {
            | Some(standard) => {
                let has_document_options = self.folder
                    || !self.content.is_empty()
                    || !self.sources.is_empty()
                    || self.image.is_some()
                    || self.target != ExportTarget::FactSheet
                    || self.since.is_some()
                    || self.through.is_some()
                    || self.full_timestamp
                    || self.show_aspect_labels
                    || self.show_aspect_scores;
                if standard == Standard::Oci || !matches!(self.format, MimeType::Json | MimeType::Yaml) {
                    Err("Choose a modeled standard and JSON or YAML schema output".into())
                } else if has_document_options {
                    Err("Schema exports cannot include documents, images or document settings".into())
                } else {
                    Ok(())
                }
            }
            | None => self.validate_document(),
        }
    }
    fn validate_document(&self) -> Result<(), String> {
        let invalid_combined_report = (!self.sources.is_empty() || self.folder)
            && (!matches!(
                (&self.format, self.target),
                (MimeType::Powerpoint, ExportTarget::FactSheet) | (MimeType::Pdf, ExportTarget::Updates | ExportTarget::FactSheet)
            ) || self.source_format != MimeType::Json
                || !self.content.is_empty()
                || self.image.is_some());
        let missing_report_end = (!self.sources.is_empty() || self.folder)
            && self.format == MimeType::Pdf
            && self.target == ExportTarget::Updates
            && self.through.is_none();
        let invalid_report_end = self.through.as_ref().is_some_and(|value| value.trim().is_empty() || value.len() > 128)
            || (self.through.is_some()
                && ((self.sources.is_empty() && !self.folder) || self.format != MimeType::Pdf || self.target != ExportTarget::Updates));
        let invalid_report_sources = self.sources.len() > 500
            || self
                .sources
                .iter()
                .any(|source| source.content.trim().is_empty() || source.content.len() > 2 * 1024 * 1024)
            || self.sources.iter().fold(0usize, |total, source| {
                total
                    .saturating_add(source.content.len())
                    .saturating_add(source.image.as_ref().map_or(0, |image| image.data_url.len()))
            }) > 32 * 1024 * 1024;
        let unsupported_output_format = ![
            MimeType::Cff,
            MimeType::Docx,
            MimeType::Json,
            MimeType::JsonLines,
            MimeType::LdJson,
            MimeType::Markdown,
            MimeType::Pdf,
            MimeType::Powerpoint,
            MimeType::RdfXml,
            MimeType::Turtle,
            MimeType::Yaml,
            MimeType::Zon,
        ]
        .contains(&self.format);
        let invalid_presentation_options = (self.full_timestamp && self.format != MimeType::Pdf)
            || (!matches!(self.format, MimeType::Pdf | MimeType::Powerpoint) && (self.show_aspect_labels || self.show_aspect_scores));
        let unsupported_document_images = (self.image.is_some() || self.sources.iter().any(|source| source.image.is_some()))
            && (self.source_format != MimeType::Json
                || self.target != ExportTarget::FactSheet
                || !matches!(self.format, MimeType::Pdf | MimeType::Powerpoint));
        if self.folder && (!self.sources.is_empty() || !self.content.is_empty() || self.image.is_some()) {
            Err("Folder reports cannot also contain workspace snapshots".into())
        } else if invalid_combined_report {
            Err("Combined reports require PowerPoint activities or PDF documents, and JSON sources without a separate selected input".into())
        } else if missing_report_end {
            Err("Combined PDF updates require an explicit exclusive end timestamp".into())
        } else if invalid_report_end {
            Err("Use an end timestamp of at most 128 bytes only for combined PDF updates".into())
        } else if invalid_report_sources {
            Err("Combined reports allow up to 500 activities, 2 MiB each and 32 MiB total including image data".into())
        } else if !self.folder && self.sources.is_empty() && (self.content.is_empty() || self.content.len() > 2 * 1024 * 1024) {
            Err("Choose a nonempty research activity of at most 2 MiB".into())
        } else if ![MimeType::Json, MimeType::Jsonc, MimeType::Ron, MimeType::Yaml, MimeType::Zon].contains(&self.source_format) {
            Err("Unsupported export source format".into())
        } else if unsupported_output_format {
            Err("Unsupported export format".into())
        } else if self.since.as_ref().is_some_and(|value| value.len() > 128 || value.trim().is_empty()) {
            Err("Use an RFC3339 updates cutoff of at most 128 bytes".into())
        } else if self.target == ExportTarget::Updates && ![MimeType::Pdf, MimeType::Docx, MimeType::Markdown].contains(&self.format) {
            Err("Updates support PDF, DOCX or Markdown".into())
        } else if self.format == MimeType::Docx && self.target != ExportTarget::Updates {
            Err("DOCX requires logbook updates".into())
        } else if invalid_presentation_options {
            Err("These presentation settings do not apply to the selected format".into())
        } else if self.target == ExportTarget::Updates && self.since.is_none() && self.sources.is_empty() && !self.folder {
            Err("Updates require a since timestamp".into())
        } else if self.target == ExportTarget::FactSheet && (self.since.is_some() || self.full_timestamp) {
            Err("Timestamp options apply only to updates".into())
        } else if unsupported_document_images {
            Err("Loaded images apply only to JSON research activity PDF and PowerPoint documents".into())
        } else {
            self.image
                .as_ref()
                .map(|image| image.prepare(&self.content).map(|_| ()))
                .transpose()
                .and_then(|_| {
                    self.sources.iter().try_for_each(|source| {
                        source
                            .image
                            .as_ref()
                            .map(|image| image.prepare(&source.content).map(|_| ()))
                            .transpose()
                            .map(|_| ())
                    })
                })
        }
    }
}
fn default_format() -> MimeType {
    MimeType::Pdf
}
#[cfg(feature = "selected-folder")]
fn folder_image(folder: &BinaryFolder, activity: &str, reference: &str) -> Result<ExportImage, String> {
    let relative =
        SafePath::new(reference).and_then(|image| SafePath::new(Path::new(activity).parent().unwrap_or_else(|| Path::new("")).join(image.as_path())));
    relative
        .map_err(|_| format!("Use a folder-relative authored image without traversal: {activity}"))
        .and_then(|path| {
            let mime = MimeType::from(reference);
            folder
                .files
                .iter()
                .find(|(name, _)| Path::new(name) == path.as_path())
                .filter(|_| Url::parse(reference).is_err() && matches!(mime, MimeType::Png | MimeType::Jpeg | MimeType::Webp))
                .map(|(_, bytes)| ExportImage {
                    reference: reference.to_owned(),
                    data_url: format!("data:{mime};base64,{}", BASE64.encode(bytes)),
                })
                .ok_or_else(|| format!("Include the authored PNG, JPEG or WebP image in the selected folder: {activity}"))
        })
}
/// Read only the native-selected, bounded PowerPoint reference deck.
pub fn read_reference(path: &Path) -> Result<Vec<u8>, String> {
    Artifact::read(path, &MimeType::Powerpoint).map(|artifact| artifact.bytes)
}
/// Find an installed browser in native-owned standard installation locations.
pub fn renderer_path() -> Option<PathBuf> {
    let paths = if cfg!(target_os = "macos") {
        vec![
            PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"),
            PathBuf::from("/Applications/Chromium.app/Contents/MacOS/Chromium"),
        ]
    } else if cfg!(windows) {
        ["PROGRAMFILES", "PROGRAMFILES(X86)", "LOCALAPPDATA"]
            .into_iter()
            .filter_map(std::env::var_os)
            .map(|root| PathBuf::from(root).join("Google/Chrome/Application/chrome.exe"))
            .collect()
    } else {
        [
            "/usr/bin/chromium",
            "/usr/bin/chromium-browser",
            "/usr/bin/google-chrome",
            "/opt/google/chrome/chrome",
        ]
        .into_iter()
        .map(PathBuf::from)
        .collect()
    };
    paths.into_iter().find(|path| path.is_file())
}
fn report_configuration(source: &Path, count: usize) -> io::Result<String> {
    Url::from_directory_path(source).map_err(|()| io::Error::new(io::ErrorKind::InvalidInput, "Invalid private report root"))
        .map(|root| json!({"schemaVersion":"2.0.0","options":{"folders":{"root":root.as_str()}},"folders":(0..count).map(|index| json!({"id":format!("activity-{index:03}"),"path":format!("activity-{index:03}/project.json")})).collect::<Vec<_>>()}).to_string())
}
fn stage_source(path: &Path, content: &str, image: Option<&ExportImage>) -> io::Result<()> {
    match image {
        | Some(image) => image
            .prepare(content)
            .map_err(|why| io::Error::new(io::ErrorKind::InvalidData, why))
            .and_then(|(name, bytes, content)| {
                path.parent()
                    .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Missing source directory"))
                    .and_then(|parent| fs::write(parent.join(name), bytes))
                    .and_then(|()| fs::write(path, content))
            }),
        | None => fs::write(path, content),
    }
}

#[cfg(test)]
mod tests;
