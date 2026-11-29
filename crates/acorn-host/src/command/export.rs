//! Bounded native artifact preparation through the fixed ACORN companion.
use super::{command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use acorn_core::util::MimeType;
use core::time::Duration;
use serde::Deserialize;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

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
/// Bytes retained exclusively by the native backend until a Save dialog.
pub struct Artifact {
    /// Bounded artifact contents.
    pub bytes: Vec<u8>,
    /// Safe suggested filename, without path authority.
    pub name: String,
}
/// Explicit, bounded content and export options; paths never enter this request.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportRequest {
    /// Selected research activity snapshot.
    pub content: String,
    /// Requested artifact format.
    #[serde(default = "default_format")]
    pub format: MimeType,
    /// Allowlisted metadata extension.
    pub source_format: MimeType,
    /// Requested document layout.
    pub target: ExportTarget,
    /// Inclusive RFC3339 cutoff for updates.
    pub since: Option<String>,
    /// Include full timestamps in updates.
    pub full_timestamp: bool,
    /// Include ASPECT chart labels.
    pub show_aspect_labels: bool,
    /// Include ASPECT chart scores.
    pub show_aspect_scores: bool,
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
        request.validate().and_then(|()| {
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
            let source = directory.path().join(format!("input.{}", request.source_format.file_type()));
            private_directory(directory.path()).and_then(|()| {
                fs::create_dir(&output).and_then(|()| fs::write(&source, &request.content))
                    .and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                    .and_then(|()| fs::write(directory.path().join(".env"), ""))
                    .map_err(|_| "Cannot stage selected export content".to_string())
            }).and_then(|()| {
                match reference {
                    | Some(bytes) => fs::write(directory.path().join("reference.pptx"),bytes).map_err(|_| "Cannot stage reference deck".to_string()),
                    | None => Ok(()),
                }
            }).and_then(|()| {
                let spec = command(companion, None).args(["--quiet", "--offline", "--no-local-database", "--no-clear-cache", "export"])
                    .arg(&source).args(["--format", request.format.metadata_format_key(), "--standard", "rads", "--output"]).arg(&output)
                    .arg("--target").arg(match request.target {ExportTarget::FactSheet => "fact-sheet", ExportTarget::Updates => "updates"})
                    .current_dir(directory.path()).env("TMPDIR", directory.path()).env("TMP", directory.path()).env("TEMP", directory.path());
                let spec = match renderer.filter(|_| request.format == MimeType::Pdf) {Some(renderer) => spec.arg("--chrome-path").arg(renderer), None => spec};
                let spec = if request.format == MimeType::Powerpoint {spec.arg("--reference").arg(directory.path().join("reference.pptx"))} else {spec};
                let spec = match &request.since { Some(since) => spec.arg("--since").arg(since), None => spec };
                let spec = if request.full_timestamp {spec.arg("--full-timestamp")} else {spec};
                let spec = if request.show_aspect_labels {spec.arg("--show-aspect-labels")} else {spec};
                let spec = if request.show_aspect_scores {spec.arg("--show-aspect-scores")} else {spec};
                let options = ExecutionOptions::new().with_cancellation(cancellation)
                    .with_capture_limits(CaptureLimits::new(Some(64 * 1024), Some(2048)))
                    .with_timeout(Duration::from_secs(120));
                spec.checked_execute(&options).map_err(|_| "Export preparation failed, timed out or was cancelled. Check the research activity, format, cutoff and any renderer requirement.".to_string())
                    .and_then(|_| match (request.target, &request.format) {
                        | (_, MimeType::Pdf | MimeType::Powerpoint) | (ExportTarget::Updates, _) => Self::collect_generated(&output, &request.format),
                        | (_, MimeType::Cff) => Self::read(&directory.path().join("CITATION.cff"), &request.format),
                        | _ => Self::read(&source.with_extension(request.format.file_type()), &request.format),
                    })
            })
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
                        if bytes.len() > MAX_ARTIFACT_BYTES {
                            Err("Generated artifact exceeds 16 MiB".into())
                        } else if bytes.is_empty() {
                            Err("Generated artifact is empty".into())
                        } else if *format == MimeType::Pdf && !bytes.starts_with(b"%PDF-") {
                            Err("Renderer did not produce a PDF".into())
                        } else if matches!(format, MimeType::Docx | MimeType::Powerpoint) && !bytes.starts_with(b"PK\x03\x04") {
                            Err("Export did not produce an Office archive".into())
                        } else if ![MimeType::Pdf, MimeType::Docx, MimeType::Powerpoint].contains(format) && core::str::from_utf8(&bytes).is_err() {
                            Err("Text export is not UTF-8".into())
                        } else {
                            Ok(Artifact {
                                bytes,
                                name: format!("acorn-export.{}", format.file_type()),
                            })
                        }
                    })
            })
    }
}
impl ExportRequest {
    /// Check source and option bounds before any native work.
    pub fn validate(&self) -> Result<(), String> {
        if self.content.is_empty() || self.content.len() > 2 * 1024 * 1024 {
            Err("Choose a nonempty research activity of at most 2 MiB".into())
        } else if ![MimeType::Json, MimeType::Jsonc, MimeType::Ron, MimeType::Yaml, MimeType::Zon].contains(&self.source_format) {
            Err("Unsupported export source format".into())
        } else if ![
            MimeType::Cff,
            MimeType::Docx,
            MimeType::Json,
            MimeType::JsonLines,
            MimeType::Markdown,
            MimeType::Pdf,
            MimeType::Powerpoint,
            MimeType::Yaml,
            MimeType::Zon,
        ]
        .contains(&self.format)
        {
            Err("Unsupported export format".into())
        } else if self.since.as_ref().is_some_and(|value| value.len() > 128 || value.trim().is_empty()) {
            Err("Use an RFC3339 updates cutoff of at most 128 bytes".into())
        } else if self.target == ExportTarget::Updates && ![MimeType::Pdf, MimeType::Docx, MimeType::Markdown].contains(&self.format) {
            Err("Updates support PDF, DOCX or Markdown".into())
        } else if self.format == MimeType::Docx && self.target != ExportTarget::Updates {
            Err("DOCX requires logbook updates".into())
        } else if (self.full_timestamp && self.format != MimeType::Pdf)
            || (!matches!(self.format, MimeType::Pdf | MimeType::Powerpoint) && (self.show_aspect_labels || self.show_aspect_scores))
        {
            Err("These presentation settings do not apply to the selected format".into())
        } else if self.target == ExportTarget::Updates && self.since.is_none() {
            Err("Updates require a since timestamp".into())
        } else if self.target == ExportTarget::FactSheet && (self.since.is_some() || self.full_timestamp) {
            Err("Timestamp options apply only to updates".into())
        } else {
            Ok(())
        }
    }
}
fn default_format() -> MimeType {
    MimeType::Pdf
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn request() -> ExportRequest {
        serde_json::from_value(json!({"content":"{}","source_format":"json","target":"fact-sheet","since":null,"full_timestamp":false,"show_aspect_labels":false,"show_aspect_scores":false})).unwrap()
    }

    #[test]
    fn test_artifact_bounds_and_type() {
        let directory = TempDir::create("pdf-artifact").unwrap();
        let output = directory.path().join("one.pdf");
        fs::write(&output, "%PDF-fixture").unwrap();
        assert_eq!(
            Artifact::collect_generated(directory.path(), &MimeType::Pdf).unwrap().bytes,
            b"%PDF-fixture"
        );
        fs::write(&output, "invalid").unwrap();
        assert!(Artifact::collect_generated(directory.path(), &MimeType::Pdf).is_err());
        fs::write(&output, vec![b'x'; MAX_ARTIFACT_BYTES + 1]).unwrap();
        assert!(Artifact::collect_generated(directory.path(), &MimeType::Pdf).is_err());
    }
    #[cfg(unix)]
    #[test]
    fn test_cancelled_export_reaps_process_and_cleans_staging() {
        let (_guard, directory, executable, digest) = super::super::tests::fixture(concat!(
            "if [ \"$1\" = --version ]; then echo 'acorn-cli ",
            env!("CARGO_PKG_VERSION"),
            "'; exit; fi\npwd > \"$(dirname \"$0\")/cwd\"\nexec sleep 30"
        ));
        let token = CancellationToken::new();
        let cancellation = token.clone();
        let marker = directory.path().join("cwd");
        let observer = marker.clone();
        let worker = std::thread::spawn(move || {
            for _ in 0..200 {
                if observer.exists() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            cancellation.cancel();
        });
        assert!(Artifact::prepare(&executable, &digest, Some(&executable), None, &request(), token).is_err());
        worker.join().unwrap();
        let staged = fs::read_to_string(marker).unwrap();
        assert!(!Path::new(staged.trim()).exists());
    }
    #[cfg(unix)]
    #[test]
    fn test_fixed_pdf_invocation() {
        let (_guard, _directory, executable, digest) = super::super::tests::fixture(concat!("if [ \"$1\" = --version ]; then echo 'acorn-cli ",env!("CARGO_PKG_VERSION"),"'; exit; fi\n[ \"$1 $2 $3 $4 $5\" = '--quiet --offline --no-local-database --no-clear-cache export' ] || exit 7\nwhile [ \"$1\" != --output ]; do shift; done\nshift\nprintf '%%PDF-fixture' > \"$1/fixture.pdf\""));
        let artifact = Artifact::prepare(&executable, &digest, Some(&executable), None, &request(), CancellationToken::new()).unwrap();
        assert_eq!(artifact.bytes, b"%PDF-fixture");
    }
    #[test]
    fn test_forged_paths_and_options_rejected() {
        for key in ["path", "output", "chrome_path", "args", "executable", "reference"] {
            let mut value = json!({"content":"{}","source_format":"json","target":"fact-sheet","since":null,"full_timestamp":false,"show_aspect_labels":false,"show_aspect_scores":false});
            value.as_object_mut().unwrap().insert(key.into(), json!("forged"));
            assert!(serde_json::from_value::<ExportRequest>(value).is_err());
        }
        let mut input = request();
        input.source_format = "../../file".into();
        assert!(input.validate().is_err());
        input = request();
        input.content = "x".repeat(2 * 1024 * 1024 + 1);
        assert!(input.validate().is_err());
        input = request();
        input.target = ExportTarget::Updates;
        assert!(input.validate().is_err());
    }
    #[test]
    fn test_format_specific_options_and_magic() {
        let mut input = request();
        input.format = MimeType::Docx;
        assert!(input.validate().is_err());
        input.target = ExportTarget::Updates;
        input.since = Some("2020-01-01T00:00:00Z".into());
        assert!(input.validate().is_ok());
        input.format = MimeType::Cff;
        assert!(input.validate().is_err());
        let directory = TempDir::create("artifact-kind").unwrap();
        let path = directory.path().join("artifact");
        fs::write(&path, b"not a zip").unwrap();
        assert!(Artifact::read(&path, &MimeType::Docx).is_err());
        fs::write(&path, [255]).unwrap();
        assert!(Artifact::read(&path, &MimeType::Markdown).is_err());
    }
    #[cfg(unix)]
    #[test]
    fn test_linked_artifact_rejected() {
        let directory = TempDir::create("pdf-symlink").unwrap();
        std::os::unix::fs::symlink("/etc/passwd", directory.path().join("fake.pdf")).unwrap();
        assert!(Artifact::collect_generated(directory.path(), &MimeType::Pdf).is_err());
    }
    #[test]
    fn test_missing_renderer_rejected_before_companion() {
        assert!(Artifact::prepare(
            Path::new("missing"),
            "",
            Some(Path::new("missing-renderer")),
            None,
            &request(),
            CancellationToken::new()
        )
        .err()
        .unwrap()
        .contains("Chrome"));
    }
    #[test]
    #[ignore = "requires ACORN_DESKTOP_TEST_COMPANION"]
    fn test_real_native_formats() {
        let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
        let companion = PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").expect("explicit test companion"));
        let digest = crate::fs::file_checksum(&companion, None).unwrap().checksum_value;
        for format in [
            MimeType::Cff,
            MimeType::Docx,
            MimeType::Json,
            MimeType::JsonLines,
            MimeType::Markdown,
            MimeType::Yaml,
            MimeType::Zon,
        ] {
            let mut input = request();
            input.content = include_str!("../../../../tests/fixtures/report/grid-resilience/index.json").into();
            input.format = format.clone();
            if format == MimeType::Docx {
                input.target = ExportTarget::Updates;
                input.since = Some("2020-01-01T00:00:00Z".into());
            }
            let artifact = Artifact::prepare(&companion, &digest, None, None, &input, CancellationToken::new()).unwrap();
            assert!(artifact.bytes.len() > 100, "{format:?}");
            if format != MimeType::Docx {
                assert!(
                    core::str::from_utf8(&artifact.bytes).unwrap().contains("Grid Resilience Studio"),
                    "{format:?}"
                );
            }
            if format == MimeType::Json {
                assert_eq!(artifact.bytes, input.content.as_bytes());
            }
            if format == MimeType::Zon {
                let mut roundtrip = request();
                roundtrip.content = String::from_utf8(artifact.bytes.clone()).unwrap();
                roundtrip.source_format = "zon".into();
                roundtrip.format = MimeType::Json;
                let restored = Artifact::prepare(&companion, &digest, None, None, &roundtrip, CancellationToken::new()).unwrap();
                assert_eq!(
                    serde_json::from_slice::<serde_json::Value>(&restored.bytes)
                        .unwrap()
                        .get("title")
                        .and_then(serde_json::Value::as_str),
                    Some("Grid Resilience Studio")
                );
                let check = serde_json::from_value(json!({"kind":"check","content":roundtrip.content,"format":"zon","standard":"rads","skip":["link","prose","quality","compute","fair","readability","crosswalk"],"offline":true,"websites":false,"consent":false})).unwrap();
                let report = super::super::local::run(&companion, &digest, &check, None, CancellationToken::new()).unwrap();
                let checks = report.get("checks").unwrap().as_array().unwrap();
                assert!(checks.is_empty(), "{report}");
                assert!(
                    report
                        .get("execution")
                        .unwrap()
                        .get("categories")
                        .unwrap()
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|category| category.get("category").unwrap() == "schema" && category.get("state").unwrap() == "executed"),
                    "{report}"
                );
            }
            if let Some(destination) = std::env::var_os("ACORN_DESKTOP_TEST_ARTIFACTS") {
                fs::write(PathBuf::from(destination).join(&artifact.name), &artifact.bytes).unwrap();
            }
        }
        let mut presentation = request();
        presentation.content = include_str!("../../../../tests/fixtures/report/grid-resilience/index.json").into();
        presentation.format = MimeType::Powerpoint;
        assert!(Artifact::prepare(&companion, &digest, None, None, &presentation, CancellationToken::new()).is_err());
        assert!(Artifact::prepare(&companion, &digest, None, Some(b"not a deck"), &presentation, CancellationToken::new()).is_err());
        let deck = Artifact::prepare(
            &companion,
            &digest,
            None,
            Some(include_bytes!("../../../../tests/fixtures/export/reference.pptx")),
            &presentation,
            CancellationToken::new(),
        )
        .unwrap();
        assert!(deck.bytes.starts_with(b"PK\x03\x04"));
        if let Some(destination) = std::env::var_os("ACORN_DESKTOP_TEST_ARTIFACTS") {
            fs::write(PathBuf::from(destination).join(&deck.name), &deck.bytes).unwrap();
        }
        let mut input = request();
        input.format = MimeType::Markdown;
        input.target = ExportTarget::Updates;
        input.since = Some("2020-01-01T00:00:00Z".into());
        input.content = include_str!("../../../../tests/fixtures/report/grid-resilience/index.json").into();
        let artifact = Artifact::prepare(&companion, &digest, None, None, &input, CancellationToken::new()).unwrap();
        assert!(core::str::from_utf8(&artifact.bytes).unwrap().contains("Grid Resilience Studio"));
    }
    #[test]
    #[ignore = "requires ACORN_DESKTOP_TEST_COMPANION and an installed renderer"]
    fn test_real_pdf_export() {
        let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
        let companion = PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").expect("explicit test companion"));
        let digest = crate::fs::file_checksum(&companion, None).unwrap().checksum_value;
        let mut input = request();
        input.content = include_str!("../../../../tests/fixtures/data/valid_project/index.json").into();
        let artifact = Artifact::prepare(&companion, &digest, renderer_path().as_deref(), None, &input, CancellationToken::new()).unwrap();
        assert!(artifact.bytes.starts_with(b"%PDF-"));
        assert!(artifact.bytes.len() > 1024);
        input.content = include_str!("../../../../tests/fixtures/report/grid-resilience/index.json").into();
        input.target = ExportTarget::Updates;
        input.since = Some("2020-01-01T00:00:00Z".into());
        input.full_timestamp = true;
        let updates = Artifact::prepare(&companion, &digest, renderer_path().as_deref(), None, &input, CancellationToken::new()).unwrap();
        assert!(updates.bytes.starts_with(b"%PDF-"));
        assert!(updates.bytes.len() > 1024);
        input.content = "{".into();
        assert!(Artifact::prepare(&companion, &digest, renderer_path().as_deref(), None, &input, CancellationToken::new()).is_err());
    }
    #[test]
    fn test_shared_format_preserves_export_defaults_and_bounds() {
        assert_eq!(request().format, MimeType::Pdf);
        let mut input = request();
        input.format = MimeType::Png;
        assert!(input.validate().is_err());
        input = request();
        input.source_format = MimeType::Pdf;
        assert!(input.validate().is_err());
        for name in ["cff", "json", "jsonl", "markdown", "pdf", "powerpoint", "yaml", "zon"] {
            let value = json!({"content":"{}","source_format":"yml","format":name,"target":"fact-sheet","since":null,"full_timestamp":false,"show_aspect_labels":false,"show_aspect_scores":false});
            let input: ExportRequest = serde_json::from_value(value).unwrap();
            assert!(input.validate().is_ok(), "{name}");
        }
    }
}
