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
#[test]
fn test_combined_pdf_requires_updates_and_explicit_end() {
    let mut report = request();
    report.content.clear();
    report.sources = vec![ExportSource {
        content: "{}".into(),
        image: None,
    }];
    report.target = ExportTarget::Updates;
    report.since = Some("2026-11-01T00:00:00Z".into());
    assert!(report.validate().is_err());
    report.through = Some("2026-12-01T00:00:00Z".into());
    assert!(report.validate().is_ok());
    report.since = None;
    assert!(report.validate().is_ok());
    report.sources.clear();
    report.folder = true;
    assert!(report.validate().is_ok());
    report.folder = false;
    report.sources.push(ExportSource {
        content: "{}".into(),
        image: None,
    });
    report.target = ExportTarget::FactSheet;
    assert!(report.validate().is_err());
    report.target = ExportTarget::Updates;
    report.through = Some(String::new());
    assert!(report.validate().is_err());
    report.through = Some("2026-12-01T00:00:00Z".into());
    report.sources.clear();
    report.content = "{}".into();
    assert!(report.validate().is_err());
}
#[test]
fn test_combined_reports_reject_ambiguous_sources_and_other_formats() {
    let mut combined = request();
    combined.format = MimeType::Powerpoint;
    combined.sources = vec![ExportSource {
        content: "{}".into(),
        image: None,
    }];
    assert!(combined.validate().is_err());
    combined.content.clear();
    assert!(combined.validate().is_ok());
    combined.format = MimeType::Pdf;
    assert!(combined.validate().is_ok());
    combined.format = MimeType::Turtle;
    assert!(combined.validate().is_err());
    combined.format = MimeType::Powerpoint;
    combined.sources = (0..501)
        .map(|_| ExportSource {
            content: "{}".into(),
            image: None,
        })
        .collect();
    assert!(combined.validate().is_err());
}
#[test]
fn test_document_image_is_bound_and_staged_under_generated_name() {
    let mut value: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../tests/fixtures/analyzer/fair/metadata-minimal-rad.json")).unwrap();
    value
        .get_mut("meta")
        .and_then(serde_json::Value::as_object_mut)
        .unwrap()
        .insert("media".into(), json!({"caption":"Authored image","contentUrl":"../../outside.png"}));
    let mut image = ExportImage {
        reference: "../../outside.png".into(),
        data_url: "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aX1sAAAAASUVORK5CYII=".into(),
    };
    let directory = TempDir::create("document-image").unwrap();
    let source = directory.path().join("project.json");
    stage_source(&source, &value.to_string(), Some(&image)).unwrap();
    let prepared: ResearchActivity = serde_json::from_str(&fs::read_to_string(source).unwrap()).unwrap();
    assert_eq!(prepared.authored_image_url().as_deref(), Some("document-image.png"));
    assert_eq!(fs::read(directory.path().join("document-image.png")).unwrap(), image.decode().unwrap().1);
    image.reference = "different.png".into();
    assert!(image.prepare(&value.to_string()).is_err());
    image.data_url = "data:image/svg+xml;base64,PHN2Zy8+".into();
    assert!(image.decode().is_err());
    image.data_url = "x".repeat(3 * 1024 * 1024 + 1);
    assert!(image.decode().is_err());
}
#[cfg(unix)]
#[test]
fn test_fixed_pdf_invocation() {
    let (_guard, _directory, executable, digest) = super::super::tests::fixture(concat!("if [ \"$1\" = --version ]; then echo 'acorn-cli ",env!("CARGO_PKG_VERSION"),"'; exit; fi\n[ \"$1 $2 $3 $4 $5\" = '--quiet --offline --no-local-database --no-clear-cache export' ] || exit 7\nwhile [ \"$1\" != --output ]; do shift; done\nshift\nprintf '%%PDF-fixture' > \"$1/fixture.pdf\""));
    let artifact = Artifact::prepare(&executable, &digest, Some(&executable), None, &request(), CancellationToken::new()).unwrap();
    assert_eq!(artifact.bytes, b"%PDF-fixture");
}
#[cfg(feature = "selected-folder")]
#[test]
fn test_folder_capture_confines_images_and_rejects_partial_snapshots() {
    let mut value: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../tests/fixtures/analyzer/fair/metadata-minimal-rad.json")).unwrap();
    value
        .get_mut("meta")
        .and_then(serde_json::Value::as_object_mut)
        .unwrap()
        .insert("media".into(), json!({"caption":"Authored image","contentUrl":"image.png"}));
    let png = BASE64
        .decode(b"iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aX1sAAAAASUVORK5CYII=")
        .unwrap();
    let mut folder = BinaryFolder {
        files: vec![("one/project.json".into(), value.to_string().into_bytes()), ("one/image.png".into(), png)],
        skipped: 0,
    };
    let selected = || {
        let mut request = request();
        request.content.clear();
        request.folder = true;
        request
    };
    let (captured, names) = selected().capture_folder(&folder).unwrap();
    assert!(!captured.folder);
    assert_eq!(captured.sources.len(), 1);
    assert_eq!(names, ["one/project.json"]);
    assert_eq!(captured.sources.first().unwrap().image.as_ref().unwrap().reference, "image.png");
    folder.skipped = 1;
    assert!(selected().capture_folder(&folder).is_err());
    folder.skipped = 0;
    *value.pointer_mut("/meta/media/contentUrl").unwrap() = json!("../one/image.png");
    folder.files.get_mut(0).unwrap().1 = value.to_string().into_bytes();
    assert!(selected().capture_folder(&folder).is_err());
    *value.pointer_mut("/meta/media/contentUrl").unwrap() = json!("missing.png");
    folder.files.get_mut(0).unwrap().1 = value.to_string().into_bytes();
    assert!(selected().capture_folder(&folder).is_err());
    folder.files.get_mut(0).unwrap().1 = b"{}".to_vec();
    assert!(selected().capture_folder(&folder).is_err());
}
#[test]
fn test_folder_request_rejects_mixed_sources_and_unsupported_formats() {
    let mut report = request();
    report.folder = true;
    assert!(report.validate().is_err());
    report.content.clear();
    assert!(report.validate().is_ok());
    report.format = MimeType::Turtle;
    assert!(report.validate().is_err());
    report.format = MimeType::Powerpoint;
    assert!(report.validate().is_ok());
    report.sources.push(ExportSource {
        content: "{}".into(),
        image: None,
    });
    assert!(report.validate().is_err());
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
fn test_full_history_combined_pdf_invocation() {
    let (_guard, _directory, executable, digest) = super::super::tests::fixture(concat!(
        "if [ \"$1\" = --version ]; then echo 'acorn-cli ",
        env!("CARGO_PKG_VERSION"),
        "'; exit; fi\n",
        "[ \"$1 $2 $3 $4 $5\" = '--quiet --offline --no-local-database --no-clear-cache report' ] || exit 7\n",
        "output=''\nthrough=''\ncombined=''\n",
        "while [ \"$#\" -gt 0 ]; do\ncase \"$1\" in\n",
        "--from|--since) exit 8 ;;\n--output) shift; output=\"$1\" ;;\n",
        "--through) shift; through=\"$1\" ;;\n--combine) combined=yes ;;\nesac\nshift\ndone\n",
        "[ \"$through\" = '2026-12-01T00:00:00Z' ] && [ \"$combined\" = yes ] || exit 9\n",
        "printf '%%PDF-fixture' > \"$output/fixture.pdf\""
    ));
    let mut report = request();
    report.content.clear();
    report.sources = vec![ExportSource {
        content: include_str!("../../../../../tests/fixtures/analyzer/fair/metadata-minimal-rad.json").into(),
        image: None,
    }];
    report.target = ExportTarget::Updates;
    report.through = Some("2026-12-01T00:00:00Z".into());
    let artifact = Artifact::prepare(&executable, &digest, Some(&executable), None, &report, CancellationToken::new()).unwrap();
    assert_eq!(artifact.bytes, b"%PDF-fixture");
}
#[cfg(unix)]
#[test]
fn test_linked_artifact_rejected() {
    let directory = TempDir::create("pdf-symlink").unwrap();
    std::os::unix::fs::symlink("/etc/passwd", directory.path().join("fake.pdf")).unwrap();
    assert!(Artifact::collect_generated(directory.path(), &MimeType::Pdf).is_err());
}
#[test]
fn test_linked_data_requires_activity_target() {
    for format in [MimeType::LdJson, MimeType::RdfXml, MimeType::Turtle] {
        let mut linked = request();
        linked.format = format;
        assert!(linked.validate().is_ok());
        linked.target = ExportTarget::Updates;
        linked.since = Some("2026-01-01T00:00:00Z".into());
        assert!(linked.validate().is_err());
    }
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
        input.content = include_str!("../../../../../tests/fixtures/report/grid-resilience/index.json").into();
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
    presentation.content = include_str!("../../../../../tests/fixtures/report/grid-resilience/index.json").into();
    presentation.format = MimeType::Powerpoint;
    assert!(Artifact::prepare(&companion, &digest, None, None, &presentation, CancellationToken::new()).is_err());
    assert!(Artifact::prepare(&companion, &digest, None, Some(b"not a deck"), &presentation, CancellationToken::new()).is_err());
    let deck = Artifact::prepare(
        &companion,
        &digest,
        None,
        Some(include_bytes!("../../../../../tests/fixtures/export/reference.pptx")),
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
    input.content = include_str!("../../../../../tests/fixtures/report/grid-resilience/index.json").into();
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
    input.content = include_str!("../../../../../tests/fixtures/data/valid_project/index.json").into();
    assert!(
        Artifact::prepare(&companion, &digest, renderer_path().as_deref(), None, &input, CancellationToken::new()).is_err(),
        "unavailable authored images must not produce a broken PDF"
    );
    let mut draft: serde_json::Value = serde_json::from_str(&input.content).unwrap();
    let metadata = draft.get_mut("meta").unwrap().as_object_mut().unwrap();
    metadata.insert("draft".into(), serde_json::json!(true));
    metadata.remove("media");
    input.content = draft.to_string();
    let artifact = Artifact::prepare(&companion, &digest, renderer_path().as_deref(), None, &input, CancellationToken::new()).unwrap();
    assert!(artifact.bytes.starts_with(b"%PDF-"));
    assert!(artifact.bytes.len() > 1024);
    if let Some(destination) = std::env::var_os("ACORN_DESKTOP_TEST_ARTIFACTS") {
        fs::write(PathBuf::from(destination).join(&artifact.name), &artifact.bytes).unwrap();
    }
    input.content = include_str!("../../../../../tests/fixtures/report/grid-resilience/index.json").into();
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
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; only exports compiled schemas offline"]
fn test_real_schema_exports_are_bounded_source_free_artifacts() {
    let companion = std::path::PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = crate::fs::file_checksum(&companion, None).unwrap().checksum_value;
    for standard in [
        "acre", "cff", "ckan", "czml", "datacite", "dcat", "dcmi", "huwise", "invenio", "kitfile", "modelkit", "rads", "raid", "text",
    ] {
        let mut schema = request();
        schema.schema = Some(serde_json::from_value(json!(standard)).unwrap());
        schema.content.clear();
        schema.format = MimeType::Json;
        let artifact = Artifact::prepare(&companion, &digest, None, None, &schema, CancellationToken::new()).expect(standard);
        let value: serde_json::Value = serde_json::from_slice(&artifact.bytes).unwrap();
        assert!(value.get("$schema").is_some_and(serde_json::Value::is_string), "{standard}");
        assert!(artifact.name.ends_with("-schema.json"));
        assert!(artifact.bytes.len() <= MAX_ARTIFACT_BYTES);
    }
    let mut schema = request();
    schema.schema = Some(Standard::ResearchActivityData);
    schema.content.clear();
    schema.format = MimeType::Yaml;
    let artifact = Artifact::prepare(&companion, &digest, None, None, &schema, CancellationToken::new()).unwrap();
    assert!(core::str::from_utf8(&artifact.bytes).unwrap().contains("$schema:"));
    assert!(artifact.name.ends_with("-schema.yaml"));
}
#[test]
fn test_schema_export_refuses_source_authority_and_document_settings() {
    let mut schema = request();
    assert!(schema.schema.is_none());
    schema.schema = Some(Standard::ResearchActivityData);
    schema.content.clear();
    schema.format = MimeType::Json;
    assert!(schema.validate().is_ok());
    schema.folder = true;
    assert!(schema.validate().is_err());
    schema.folder = false;
    schema.image = Some(ExportImage {
        data_url: "invalid".into(),
        reference: "image.png".into(),
    });
    assert!(schema.validate().is_err());
    schema.image = None;
    schema.since = Some("2026-11-01T00:00:00Z".into());
    assert!(schema.validate().is_err());
    schema.since = None;
    schema.schema = Some(Standard::Oci);
    assert!(schema.validate().is_err());
    schema.schema = Some(Standard::ResearchActivityData);
    schema.format = MimeType::Pdf;
    assert!(schema.validate().is_err());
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
