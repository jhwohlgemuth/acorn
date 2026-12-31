//! Tests for the format command
//!
//! This test suite validates the format command functionality including:
//! - Dry run mode (no file modification)
//! - Formatting files with no changes needed
//! - Formatting files with changes
//! - Processing multiple files
//!
//! Test artifacts are created in `target/test_artifacts/` and cleaned up
//! automatically via the `TestCleanup` Drop implementation.
//!
//! Note: Tests run in online mode as format command doesn't support offline yet.
use crate::cli::arguments::EnrichArgs;
use crate::cli::{Arguments, CommandOptions, Commands};
use crate::commands::format::{format_diff, format_file, run};
use crate::commands::review::tests::{model, EVIDENCE, MISSION};
use crate::test::util::{capture_logs, fixture_path, temp_test_dir, TestCleanup};
use acorn::io::slice_path;
use acorn::util::constants::app::DISPLAY_PATH_CHARACTER_COUNT;
use acorn_core::util::MimeType;
use acorn_schema::codec::DocumentCodec;
use acorn_schema::standard::cff::Cff;
use acorn_schema::standard::dublin_core::DublinCoreDocument;
use acorn_schema::standard::rads::{ActivityOrganization, ResearchActivity};
use acorn_schema::standard::zon;
use acorn_schema::standard::Standard;
use acorn_schema::vocabulary::VocabularyFuzzyMode;
use assert_cmd::Command;
use clap::Parser;
use clap_verbosity_flag::Verbosity;
use color_eyre::eyre::Result;
use serde_json::{json, Value};
use std::fs;
use std::fs::copy;
use std::path::{Path, PathBuf};

const OFFLINE: bool = false;

/// Enrichment options as the command line reads them.
fn enrichment(options: &[&str]) -> EnrichArgs {
    let command = ["acorn", "format"].into_iter().chain(options.iter().copied());
    let parsed = match Arguments::try_parse_from(command).unwrap().command {
        | Some(Commands::Format(arguments)) => Some(arguments.enrichment),
        | _ => None,
    };
    parsed.unwrap()
}
fn format_options(path: &Path, dry_run: bool) -> CommandOptions {
    CommandOptions::init()
        .maybe_path(Some(path.to_path_buf()))
        .dry_run(dry_run)
        .fuzzy(VocabularyFuzzyMode::Strict)
        .interactive(false)
        .no_color(true)
        .offline(OFFLINE)
        .threads(1)
        .verbose(Verbosity::new(0, 0))
        .build()
}
/// Write a formatted activity without sections, and a document that states its mission.
async fn draft(folder: &Path) -> (PathBuf, PathBuf) {
    let (path, evidence) = (folder.join("index.json"), folder.join("notes.txt"));
    let data = ResearchActivity {
        sections: None,
        title: "Private River Draft".to_string(),
        ..ResearchActivity::default()
    };
    fs::write(&path, serde_json::to_string_pretty(&data).unwrap()).unwrap();
    fs::write(&evidence, EVIDENCE).unwrap();
    run(&None, &enrichment(&[]), Standard::ResearchActivityData, &format_options(&path, false))
        .await
        .unwrap();
    (path, evidence)
}
fn read_report(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[cfg(feature = "exec")]
#[tokio::test]
async fn test_configured_format_gate_prevents_write() -> Result<()> {
    let temp_dir = temp_test_dir("format_configured_gate");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = fixture_path("data/format/unresolved_changes/index.json");
    let dest_file = temp_dir.join("index.json");
    copy(&source, &dest_file)?;
    let original = fs::read_to_string(&dest_file)?;
    let script_root = temp_dir.join(".acorn");
    fs::create_dir(&script_root)?;
    fs::write(
        script_root.join("quality.rhai"),
        "// @acorn-exec-v0.2.0\nfn evaluate(context) { #{findings: [#{rule_id: \"format-gate\", severity: \"error\", message: \"blocked\"}]} }",
    )?;
    let config = temp_dir.join(".acorn.json");
    fs::write(&config, r#"{"scripts":[{"path":"quality","hooks":["format"]}]}"#)?;
    let result = run(
        &Some(config),
        &enrichment(&[]),
        Standard::ResearchActivityData,
        &CommandOptions::init()
            .maybe_path(Some(dest_file.clone()))
            .dry_run(false)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(true)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(result.is_err(), "error finding must block the format proposal");
    assert_eq!(fs::read_to_string(dest_file)?, original);
    Ok(())
}
#[cfg(feature = "exec")]
#[tokio::test]
async fn test_configured_format_missing_path_prevents_write() {
    let temp_dir = temp_test_dir("format_missing_config");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = fixture_path("data/format/unresolved_changes/index.json");
    let dest_file = temp_dir.join("index.json");
    copy(&source, &dest_file).expect("copy format fixture");
    let original = fs::read_to_string(&dest_file).expect("read original fixture");
    let result = run(
        &Some(temp_dir.join("missing.json")),
        &enrichment(&[]),
        Standard::ResearchActivityData,
        &CommandOptions::init()
            .maybe_path(Some(dest_file.clone()))
            .dry_run(false)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(true)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(
        result.is_err_and(|why| why.to_string().contains("Configuration file does not exist")),
        "missing explicit configuration must fail"
    );
    assert_eq!(fs::read_to_string(dest_file).expect("read unchanged fixture"), original);
}
#[cfg(not(feature = "exec"))]
#[tokio::test]
async fn test_configured_format_requires_exec_feature() {
    let temp_dir = temp_test_dir("format_config_requires_exec");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = fixture_path("data/format/unresolved_changes/index.json");
    let dest_file = temp_dir.join("index.json");
    copy(&source, &dest_file).expect("copy format fixture");
    let original = fs::read_to_string(&dest_file).expect("read original fixture");
    let config = temp_dir.join(".acorn.json");
    fs::write(&config, "{}").expect("write application configuration");
    let result = run(
        &Some(config),
        &enrichment(&[]),
        Standard::ResearchActivityData,
        &CommandOptions::init()
            .maybe_path(Some(dest_file.clone()))
            .dry_run(false)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(true)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(
        result.is_err_and(|why| why.to_string().contains("--config requires the `exec` feature")),
        "configuration must not be ignored without Rhai support"
    );
    assert_eq!(fs::read_to_string(dest_file).expect("read unchanged fixture"), original);
}
#[tokio::test]
async fn test_format_acre_directory_only_formats_canonical_names() -> Result<()> {
    let temp_dir = temp_test_dir("format_acre_directory");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let canonical = temp_dir.join(".acorn.json");
    let custom = temp_dir.join("custom.json");
    let canonical_ron = temp_dir.join(".acorn.ron");
    let custom_ron = temp_dir.join("custom.ron");
    let content = "{\"schemaVersion\":\"2.0.0\"}";
    fs::write(&canonical, content)?;
    fs::write(&custom, content)?;
    fs::write(&canonical_ron, "// removed\n{\"models\":[\"acme/example\"]}")?;
    fs::write(&custom_ron, "// retained\n{}")?;
    let result = run(
        &None,
        &enrichment(&[]),
        Standard::ApplicationConfigurationResearchEnablement,
        &CommandOptions::init()
            .maybe_path(Some(temp_dir))
            .dry_run(false)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(true)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(result.is_ok(), "ACRE directory formatting should succeed: {result:?}");
    assert_eq!(fs::read_to_string(custom)?, content);
    assert_eq!(fs::read_to_string(canonical)?, "{ \"schemaVersion\": \"2.0.0\" }\n");
    let formatted_ron = fs::read_to_string(canonical_ron)?;
    assert!(!formatted_ron.contains("removed"));
    assert!(!formatted_ron.contains("schemaVersion"));
    assert!(formatted_ron.ends_with('\n'));
    assert_eq!(fs::read_to_string(custom_ron)?, "// retained\n{}");
    Ok(())
}
#[tokio::test]
async fn test_format_acre_jsonc_preserves_comments_trailing_commas_and_legacy_version_omission() -> Result<()> {
    let temp_dir = temp_test_dir("format_acre_jsonc");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let path = temp_dir.join("custom.jsonc");
    fs::write(
        &path,
        "{\r\n// keep this comment\r\n\"scripts\":[\r\n{\r\n\"path\":\"quality\",\r\n\"hooks\":[\r\n\"format\",\r\n],\r\n},\r\n],\r\n}\r\n",
    )?;
    let result = run(
        &None,
        &enrichment(&[]),
        Standard::ApplicationConfigurationResearchEnablement,
        &CommandOptions::init()
            .maybe_path(Some(path.clone()))
            .dry_run(false)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(true)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(result.is_ok(), "ACRE JSONC formatting should succeed: {result:?}");
    let formatted = fs::read_to_string(path)?;
    assert!(formatted.contains("// keep this comment"));
    assert!(formatted.contains("  \"scripts\""));
    assert!(formatted.contains("\"format\",\n"), "{formatted}");
    assert!(!formatted.contains("schemaVersion"));
    assert!(!formatted.contains("\r\n"));
    assert!(formatted.ends_with('\n'));
    Ok(())
}
#[tokio::test]
async fn test_format_acre_rejects_workflow_options_without_loading_config() -> Result<()> {
    let temp_dir = temp_test_dir("format_acre_options");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let path = temp_dir.join(".acorn.yaml");
    fs::write(&path, "schemaVersion: 2.0.0\n")?;
    let missing = temp_dir.join("missing.json");
    let result = run(
        &Some(missing),
        &enrichment(&[]),
        Standard::ApplicationConfigurationResearchEnablement,
        &CommandOptions::init()
            .maybe_path(Some(path))
            .dry_run(false)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(true)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(result.is_err_and(|why| why.to_string().contains("--config is not supported")));
    Ok(())
}

#[tokio::test]
async fn test_format_acre_ron_dry_run_write_and_invalid_preservation() -> Result<()> {
    let temp_dir = temp_test_dir("format_acre_ron");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let path = temp_dir.join("custom.ron");
    let source = "// removed on write\n{\"models\":[\"acme/example\"]}";
    fs::write(&path, source)?;
    let options = |dry_run| {
        CommandOptions::init()
            .maybe_path(Some(path.clone()))
            .dry_run(dry_run)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(true)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build()
    };
    run(
        &None,
        &enrichment(&[]),
        Standard::ApplicationConfigurationResearchEnablement,
        &options(true),
    )
    .await?;
    assert_eq!(fs::read_to_string(&path)?, source);
    run(
        &None,
        &enrichment(&[]),
        Standard::ApplicationConfigurationResearchEnablement,
        &options(false),
    )
    .await?;
    let formatted = fs::read_to_string(&path)?;
    assert!(!formatted.contains("removed on write"));
    assert!(!formatted.contains("schemaVersion"));
    run(
        &None,
        &enrichment(&[]),
        Standard::ApplicationConfigurationResearchEnablement,
        &options(false),
    )
    .await?;
    assert_eq!(fs::read_to_string(&path)?, formatted);
    fs::write(&path, "{\"models\":[}")?;
    assert!(run(
        &None,
        &enrichment(&[]),
        Standard::ApplicationConfigurationResearchEnablement,
        &options(false)
    )
    .await
    .is_err());
    assert_eq!(fs::read_to_string(&path)?, "{\"models\":[}");
    Ok(())
}
#[tokio::test]
async fn test_format_acre_toml_directory_validates_and_keeps_content() -> Result<()> {
    let temp_dir = temp_test_dir("format_acre_toml");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let path = temp_dir.join(".acorn.toml");
    let source = "# keep this comment\nmodels = [\"acme/example\"]\n";
    fs::write(&path, source)?;
    let options = CommandOptions::init()
        .maybe_path(Some(temp_dir))
        .dry_run(false)
        .fuzzy(VocabularyFuzzyMode::Strict)
        .interactive(false)
        .no_color(true)
        .offline(OFFLINE)
        .threads(1)
        .verbose(Verbosity::new(0, 0))
        .build();
    let result = run(&None, &enrichment(&[]), Standard::ApplicationConfigurationResearchEnablement, &options).await;
    assert!(result.is_ok(), "ACRE TOML formatting should succeed: {result:?}");
    assert_eq!(fs::read_to_string(&path)?, source);
    fs::write(&path, "models = [\n")?;
    assert!(
        run(&None, &enrichment(&[]), Standard::ApplicationConfigurationResearchEnablement, &options)
            .await
            .is_err()
    );
    assert_eq!(fs::read_to_string(&path)?, "models = [\n");
    Ok(())
}
#[tokio::test]
async fn test_format_acre_yaml_preserves_comments_and_legacy_version_omission() -> Result<()> {
    let temp_dir = temp_test_dir("format_acre_yaml");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let path = temp_dir.join(".acorn.yml");
    fs::write(&path, "# keep this comment\r\nscripts:\r\n- path: quality\r\n  hooks: [format]\r\n")?;
    let result = run(
        &None,
        &enrichment(&[]),
        Standard::ApplicationConfigurationResearchEnablement,
        &CommandOptions::init()
            .maybe_path(Some(path.clone()))
            .dry_run(false)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(true)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(result.is_ok(), "ACRE YAML formatting should succeed: {result:?}");
    let formatted = fs::read_to_string(path)?;
    assert!(formatted.contains("# keep this comment"));
    assert!(formatted.contains("scripts:\n  - path: quality"));
    assert!(!formatted.contains("schemaVersion"));
    assert!(!formatted.contains("\r\n"));
    assert!(formatted.ends_with('\n'));
    Ok(())
}
#[tokio::test]
async fn test_format_asks_a_model_only_on_request_and_never_saves_its_text() {
    let temp_dir = temp_test_dir("format_agent");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let (path, evidence) = draft(&temp_dir).await;
    let original = fs::read_to_string(&path).unwrap();
    let proposal = json!({"path": "sections.mission", "values": [MISSION], "evidence": EVIDENCE});
    let (base, requests) = model(json!({"proposals": [proposal], "refusal": null})).await;
    let found = temp_dir.join("found.txt");
    let (evidence, report) = (evidence.display().to_string(), found.display().to_string());
    let plain = ["--enrich", "--provider", "ror", "--report", report.as_str()];
    let standard = Standard::ResearchActivityData;
    run(&None, &enrichment(&plain), standard, &format_options(&path, false)).await.unwrap();
    let without = read_report(&found);
    assert_eq!(without.pointer("/0/assistance"), Some(&json!("not-requested")));
    assert!(requests.lock().unwrap().is_empty());
    let agent = [
        "--inference",
        "ollama",
        "--model",
        "fixture-model",
        "--endpoint-mode",
        "chat-completions",
        "--base-url",
        base.as_str(),
        "--evidence",
        evidence.as_str(),
    ];
    let options = plain.into_iter().chain(agent).collect::<Vec<_>>();
    for dry_run in [true, false] {
        run(&None, &enrichment(&options), standard, &format_options(&path, dry_run))
            .await
            .unwrap();
        let with = read_report(&found);
        assert_eq!(with.pointer("/0/report"), without.pointer("/0/report"));
        assert_eq!(with.pointer("/0/changed"), Some(&json!(false)));
        assert_eq!(with.pointer("/0/assistance/answered/proposals/0/values/0"), Some(&json!(MISSION)));
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }
    let sent = requests.lock().unwrap();
    assert_eq!(sent.len(), 2);
    let request = sent.first().unwrap().to_string();
    assert!(request.contains(EVIDENCE) && request.contains("notes.txt"));
    assert!(!request.contains("Private River Draft") && !request.contains("format_agent"));
}
#[tokio::test]
async fn test_format_continues_when_the_model_declines() {
    let temp_dir = temp_test_dir("format_agent_declines");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let (path, evidence) = draft(&temp_dir).await;
    let (base, requests) = model(json!({"proposals": [], "refusal": "No"})).await;
    let found = temp_dir.join("found.txt");
    let (evidence, report) = (evidence.display().to_string(), found.display().to_string());
    let options = [
        "--enrich",
        "--provider",
        "ror",
        "--report",
        report.as_str(),
        "--inference",
        "ollama",
        "--model",
        "fixture-model",
        "--endpoint-mode",
        "chat-completions",
        "--base-url",
        base.as_str(),
        "--evidence",
        evidence.as_str(),
    ];
    let result = run(
        &None,
        &enrichment(&options),
        Standard::ResearchActivityData,
        &format_options(&path, false),
    )
    .await;
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(requests.lock().unwrap().len(), 1);
    assert!(read_report(&found).pointer("/0/assistance/unavailable/request").is_some());
}
#[test]
fn test_format_diff_escapes_controls_and_replaces_oversize_output() {
    let colored = format_diff("old\n", "new\u{9b}2J\n", Path::new("activity.json"), true);
    assert!(colored.contains("new\\u{9b}2J"));
    let oversize = format_diff("", &"a\n".repeat(20_001), Path::new("activity.json"), false);
    assert_eq!(oversize, "Diff omitted: diff exceeded the line limit of 20000\n");
}
#[test]
fn test_format_diff_uses_labeled_unified_output_and_optional_color() {
    let plain = format_diff("old\n", "new\n", Path::new("activity.json"), false);
    let colored = format_diff("old\n", "new\n", Path::new("activity.json"), true);
    assert!(plain.starts_with("--- a/activity.json\n+++ b/activity.json\n@@"));
    assert!(plain.contains("-old\n+new\n"));
    assert!(!plain.contains('\u{1b}'));
    assert!(colored.contains('\u{1b}'));
}
#[tokio::test]
async fn test_format_dispatches_cff_and_rejects_unsupported_provider() {
    let temp_dir = temp_test_dir("format_cff");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let path = temp_dir.join("CITATION.cff");
    let cff = Cff {
        title: "Example".to_string(),
        ..Cff::default()
    };
    fs::write(&path, serde_norway::to_string(&cff).expect("serialize CFF")).expect("write CFF");
    let formatted = run(
        &None,
        &enrichment(&[]),
        Standard::CitationFileFormat,
        &CommandOptions::init()
            .maybe_path(Some(path.clone()))
            .dry_run(false)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(true)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(formatted.is_ok(), "CFF formatting should use the selected standard");
    let unsupported = run(
        &None,
        &enrichment(&["--enrich", "--provider", "ror"]),
        Standard::CitationFileFormat,
        &CommandOptions::init()
            .maybe_path(Some(path))
            .dry_run(true)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(true)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(unsupported.is_err_and(|why| why.to_string().contains("Only the ORCID provider")));
}
#[tokio::test]
async fn test_format_dry_run() -> Result<()> {
    let temp_dir = temp_test_dir("format_dry_run");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = fixture_path("data/format/unresolved_changes/index.json");
    let dest_file = temp_dir.join("index.json");
    copy(&source, &dest_file)?;
    let original = fs::read_to_string(&dest_file)?;
    let path = Some(dest_file.clone());
    let result = run(
        &None,
        &enrichment(&[]),
        Standard::ResearchActivityData,
        &CommandOptions::init()
            .maybe_path(path.clone())
            .dry_run(true)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(false)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(result.is_ok(), "Format dry run should succeed");
    assert_eq!(fs::read_to_string(dest_file)?, original);
    Ok(())
}
#[tokio::test]
async fn test_format_dublin_core_turtle() -> Result<()> {
    let temp_dir = temp_test_dir("format_dublin_core_turtle");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = temp_dir.join("metadata.ttl");
    fs::write(
        &source,
        "@prefix dcterms: <http://purl.org/dc/terms/> .\n<https://example.org/work> dcterms:subject \"metadata\" ; dcterms:title \"Example\" .\n",
    )?;
    run(
        &None,
        &enrichment(&[]),
        Standard::DublinCore,
        &CommandOptions::init()
            .maybe_path(Some(source.clone()))
            .dry_run(false)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(true)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await?;
    let formatted = fs::read_to_string(source)?;
    assert!(DublinCoreDocument::decode(&formatted, &MimeType::Turtle).is_ok());
    Ok(())
}
#[tokio::test]
async fn test_format_enrich_dry_run_does_not_write() -> Result<()> {
    let temp_dir = temp_test_dir("format_enrich_dry_run");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let dest_file = temp_dir.join("index.json");
    let mut data = ResearchActivity::default();
    data.meta.organizations = Some(vec![ActivityOrganization::init().name("https://ror.org/01qz5mb56").build()].into());
    let original = serde_json::to_string_pretty(&data)?;
    fs::write(&dest_file, &original)?;
    let result = run(
        &None,
        &enrichment(&["--enrich", "--provider", "ror"]),
        Standard::ResearchActivityData,
        &CommandOptions::init()
            .maybe_path(Some(dest_file.clone()))
            .dry_run(true)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(true)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(result.is_ok(), "Enriched dry run should succeed");
    assert_eq!(fs::read_to_string(dest_file)?, original);
    Ok(())
}
#[tokio::test]
async fn test_format_enrich_offline_fails_without_writing() -> Result<()> {
    let temp_dir = temp_test_dir("format_enrich_offline");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = fixture_path("data/format/unresolved_changes/index.json");
    let dest_file = temp_dir.join("index.json");
    copy(&source, &dest_file)?;
    let original = fs::read_to_string(&dest_file)?;
    let result = run(
        &None,
        &enrichment(&["--enrich", "--provider", "ror"]),
        Standard::ResearchActivityData,
        &CommandOptions::init()
            .maybe_path(Some(dest_file.clone()))
            .dry_run(false)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(false)
            .offline(true)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(result.is_err(), "Offline enrichment should fail");
    assert_eq!(fs::read_to_string(dest_file)?, original);
    Ok(())
}
#[test]
fn test_format_file_logs_path_for_changes() -> Result<()> {
    let temp_dir = temp_test_dir("format_logs_changes");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = fixture_path("data/format/unresolved_changes/index.json");
    let dest_file = temp_dir.join("index.json");
    copy(&source, &dest_file)?;
    let options = CommandOptions::init().no_color(true).build();
    let (result, logs) = capture_logs(|| format_file::<ResearchActivity>(&dest_file, &options));
    result.expect("format changed file");
    assert!(logs.contains("Formatted"));
    assert!(logs.contains(&dest_file.display().to_string()));
    Ok(())
}
#[test]
fn test_format_file_logs_path_for_no_changes() -> Result<()> {
    let temp_dir = temp_test_dir("format_logs_no_changes");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = fixture_path("data/format/no_changes/index.json");
    let dest_file = temp_dir.join("index.json");
    copy(&source, &dest_file)?;
    let options = CommandOptions::init().no_color(true).build();
    let (result, logs) = capture_logs(|| format_file::<ResearchActivity>(&dest_file, &options));
    result.expect("format unchanged file");
    let message_index = logs.find("No format changes for").expect("no-change message");
    assert_eq!(logs.as_bytes().get(message_index.saturating_sub(1)), Some(&b' '));
    assert!(logs.contains("INFO"));
    assert!(logs.contains("SKIP"));
    assert!(!logs.contains("WARN"));
    assert!(logs.contains(&slice_path(&dest_file, DISPLAY_PATH_CHARACTER_COUNT)));
    assert!(!logs.contains(&dest_file.display().to_string()));
    Ok(())
}
#[tokio::test]
async fn test_format_multiple_files() -> Result<()> {
    let temp_dir = temp_test_dir("format_multiple");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    for (i, fixture) in ["data/valid_project/index.json", "data/valid_highlight/index.json"].iter().enumerate() {
        let source = fixture_path(fixture);
        let dest_file = temp_dir.join(format!("file_{}.json", i));
        copy(&source, &dest_file)?;
    }
    let path = Some(temp_dir);
    let result = run(
        &None,
        &enrichment(&[]),
        Standard::ResearchActivityData,
        &CommandOptions::init()
            .maybe_path(path.clone())
            .dry_run(false)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(false)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(result.is_ok(), "Format multiple files should succeed");
    Ok(())
}
#[tokio::test]
async fn test_format_no_changes_needed() -> Result<()> {
    let temp_dir = temp_test_dir("format_no_changes");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    // Copy fixture to temp directory
    let source = fixture_path("data/format/no_changes/index.json");
    let dest_file = temp_dir.join("index.json");
    copy(&source, &dest_file)?;
    let original_permissions = fs::metadata(&dest_file)?.permissions();
    let mut read_only_permissions = original_permissions.clone();
    read_only_permissions.set_readonly(true);
    fs::set_permissions(&dest_file, read_only_permissions)?;
    let path = Some(dest_file.clone());
    let result = run(
        &None,
        &enrichment(&[]),
        Standard::ResearchActivityData,
        &CommandOptions::init()
            .maybe_path(path.clone())
            .dry_run(false)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(false)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    fs::set_permissions(dest_file, original_permissions)?;
    assert!(result.is_ok(), "Format with no changes should succeed");
    Ok(())
}
#[test]
fn test_format_program_reports_a_failed_lookup() {
    let temp_dir = temp_test_dir("format_program");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let path = temp_dir.join("index.json");
    let source = fixture_path("data/format/unresolved_changes/index.json");
    copy(&source, &path).unwrap();
    // The program itself runs, because a lookup needs more stack than Windows gives a main thread.
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .env("ROR_SERVER_HOST", "127.0.0.1:9")
        .args([
            "--no-local-database",
            "format",
            "--enrich",
            "--provider",
            "ror",
            "--dry-run",
            "--no-color",
        ])
        .arg(&path)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    let shown = path.canonicalize().unwrap().display().to_string();
    let heading = format!("Enrichment of {}", shown.trim_start_matches(r"\\?\"));
    assert!(text.starts_with(&heading), "{output:?}");
    assert!(text.contains("Failed lookups:\n  - ror: "), "{text}");
    assert!(text.contains("Next steps:"), "{text}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("1 provider failure"), "{output:?}");
    assert_eq!(fs::read_to_string(&path).unwrap(), fs::read_to_string(&source).unwrap());
}
#[tokio::test]
async fn test_format_refuses_enrichment_options_that_cannot_be_honored() {
    let temp_dir = temp_test_dir("format_enrich_refusals");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let (path, evidence) = draft(&temp_dir).await;
    let original = fs::read_to_string(&path).unwrap();
    let second = temp_dir.join("second.json");
    copy(&path, &second).unwrap();
    let citation = temp_dir.join("CITATION.cff");
    fs::write(
        &citation,
        "cff-version: 1.2.0\nmessage: Cite this\ntitle: Example\nauthors:\n  - name: Team\n",
    )
    .unwrap();
    let (evidence, input) = (evidence.display().to_string(), path.display().to_string());
    let missing = temp_dir.join("missing.txt").display().to_string();
    let found = temp_dir.join("found.txt").display().to_string();
    let enrich = ["--enrich", "--provider", "ror"];
    let model = ["--inference", "ollama", "--model", "fixture-model", "--evidence"];
    let rad = Standard::ResearchActivityData;
    let with = |extra: &[&str]| enrichment(&enrich.iter().chain(extra).copied().collect::<Vec<_>>());
    let ask = |document: &str| with(&model.into_iter().chain([document]).collect::<Vec<_>>());
    for (options, standard, target, message) in [
        (ask(&evidence), rad, temp_dir.as_path(), "one file at a time"),
        (ask(&missing), rad, path.as_path(), "Cannot read the source document"),
        (with(&["--report", input.as_str()]), rad, path.as_path(), "would replace a file"),
        (
            enrichment(&["--enrich", "--report", found.as_str()]),
            Standard::CitationFileFormat,
            citation.as_path(),
            "not supported",
        ),
    ] {
        let failure = run(&None, &options, standard, &format_options(target, false))
            .await
            .unwrap_err()
            .to_string();
        assert!(failure.contains(message), "{failure}");
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    assert!(!Path::new(&found).exists());
}
#[tokio::test]
async fn test_format_replaces_only_its_own_earlier_report() {
    let temp_dir = temp_test_dir("format_earlier_report");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let (path, _) = draft(&temp_dir).await;
    let found = temp_dir.join("found.json");
    let report = found.display().to_string();
    let options = enrichment(&["--enrich", "--provider", "ror", "--report", report.as_str()]);
    let standard = Standard::ResearchActivityData;
    for _ in 0..2 {
        run(&None, &options, standard, &format_options(&temp_dir, false)).await.unwrap();
        let entries = read_report(&found);
        assert_eq!(entries.as_array().map(Vec::len), Some(1));
        let source = entries.pointer("/0/source").and_then(Value::as_str).unwrap();
        assert!(source.ends_with("index.json"), "{source}");
    }
    copy(&path, &found).unwrap();
    let refused = run(&None, &options, standard, &format_options(&temp_dir, false)).await;
    assert!(refused.unwrap_err().to_string().contains("would replace a file"));
    assert_eq!(fs::read_to_string(&found).unwrap(), fs::read_to_string(&path).unwrap());
}
#[tokio::test]
async fn test_format_with_changes() -> Result<()> {
    let temp_dir = temp_test_dir("format_with_changes");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    // Copy fixture to temp directory
    let source = fixture_path("data/format/unresolved_changes/index.json");
    let dest_file = temp_dir.join("index.json");
    copy(&source, &dest_file)?;
    let path = Some(dest_file.clone());
    let result = run(
        &None,
        &enrichment(&[]),
        Standard::ResearchActivityData,
        &CommandOptions::init()
            .maybe_path(path.clone())
            .dry_run(false)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(false)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(result.is_ok(), "Format with changes should succeed");
    let formatted_content = fs::read_to_string(&dest_file)?;
    let parsed: serde_json::Value = serde_json::from_str(&formatted_content)?;
    assert!(parsed.is_object(), "Formatted file should be valid JSON");
    Ok(())
}
#[tokio::test]
async fn test_format_zonf_with_changes() -> Result<()> {
    let temp_dir = temp_test_dir("format_zonf_with_changes");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = fixture_path("data/format/unresolved_changes/index.json");
    let activity: ResearchActivity = serde_json::from_str(&fs::read_to_string(source)?)?;
    let destination = temp_dir.join("index.zonf");
    fs::write(&destination, zon::encode(&activity)?)?;
    let result = run(
        &None,
        &enrichment(&[]),
        Standard::ResearchActivityData,
        &CommandOptions::init()
            .maybe_path(Some(destination.clone()))
            .dry_run(false)
            .fuzzy(VocabularyFuzzyMode::Strict)
            .interactive(false)
            .no_color(false)
            .offline(OFFLINE)
            .threads(1)
            .verbose(Verbosity::new(0, 0))
            .build(),
    )
    .await;
    assert!(result.is_ok(), "Format ZON with changes should succeed");
    assert!(zon::decode::<ResearchActivity>(&fs::read_to_string(destination)?).is_ok());
    Ok(())
}
