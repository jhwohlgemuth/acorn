#![allow(clippy::indexing_slicing)]
mod robustness;

use super::*;
use crate::cli::{arguments::Gather, Arguments, Commands};
use crate::commands::review::tests::{model, EVIDENCE, MISSION};
use acorn::io::enrichment::planner::Capability;
use acorn::io::write_file;
use acorn_core::options::CommonRuntime;
use assert_cmd::Command;
use clap::Parser;
use serde_json::Value;
use std::{env::temp_dir, fs::read_to_string};
use tempfile::{tempdir, TempDir};

fn agent<'a>(base: &'a str, notes: &'a str) -> [&'a str; 10] {
    [
        "--inference",
        "ollama",
        "--model",
        "fixture-model",
        "--endpoint-mode",
        "chat-completions",
        "--base-url",
        base,
        "--evidence",
        notes,
    ]
}
/// Gather options as the command line reads them.
fn arguments(options: &[&str]) -> Gather {
    let command = ["acorn", "gather"].into_iter().chain(options.iter().copied());
    let parsed = match Arguments::try_parse_from(command).unwrap().command {
        | Some(Commands::Gather(arguments)) => Some(*arguments),
        | _ => None,
    };
    parsed.unwrap()
}
fn assert_raw_rrid_fixture(extension: &str) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/rrid/discovery")
        .with_extension(extension);
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .args([
            "--offline",
            "--no-local-database",
            "gather",
            "--raw",
            path.to_str().expect("RRID fixture path should be UTF-8"),
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "RRID:IMSR_JAX:000664\n");
}
/// Write an activity without sections, and a document that states its mission.
fn draft() -> (TempDir, PathBuf, String) {
    let folder = tempdir().unwrap();
    let (path, notes) = (folder.path().join("index.json"), folder.path().join("notes.txt"));
    let mut data = ResearchActivity {
        sections: None,
        title: "Private River Draft".to_string(),
        ..ResearchActivity::default()
    };
    // A known ORCID needs no lookup.
    data.contact.identifier = Some("0000-0002-1825-0097".to_string());
    data.meta.technology = vec!["React.js".to_string()];
    write_file(path.clone(), serde_json::to_string_pretty(&data).unwrap()).unwrap();
    write_file(notes.clone(), EVIDENCE.to_string()).unwrap();
    (folder, path, notes.display().to_string())
}
/// Gather with enrichment and return the result, the gather report and the enrichment report.
async fn gather(input: &Path, options: &[&str]) -> (ApiResult<()>, Value, Value) {
    let (options, enrichment, found) = request(input, options);
    let output = options.output.clone().unwrap();
    let result = run(options, None, None, Some(enrichment)).await;
    (result, read_json(&output), read_json(&found))
}
/// The program with every provider that it may ask at a closed port.
fn isolated(options: &[&str]) -> Command {
    let hosts = ["CITEAS_SERVER_HOST", "OPENALEX_API_HOST", "ORCID_SERVER_HOST", "ROR_SERVER_HOST"];
    let mut command = Command::cargo_bin("acorn").unwrap();
    command
        .envs(hosts.map(|name| (name, "127.0.0.1:9")))
        .arg("--no-local-database")
        .args(options);
    command
}
fn read_json(path: &Path) -> Value {
    serde_json::from_str(&read_to_string(path).unwrap_or_default()).unwrap_or_default()
}
/// Options for one enriched run that asks no public service, and the path of its enrichment report.
fn request(input: &Path, options: &[&str]) -> (Options, Enrichment, PathBuf) {
    let folder = tempdir().unwrap().keep();
    let (input, output, found) = (input.display().to_string(), folder.join("gathered.json"), folder.join("found.json"));
    let report = found.display().to_string();
    let base = [input.as_str(), "--enrich", "--report", report.as_str()];
    let command = base.into_iter().chain(options.iter().copied()).collect::<Vec<_>>();
    let enrichment = Enrichment::from_args(&arguments(&command), false).unwrap().unwrap();
    let plan = EnrichmentPlan::new(PlanOptions {
        capabilities: vec![Capability::Vocabulary],
        ..PlanOptions::default()
    });
    let capabilities = AssistedPlan {
        plan: plan.unwrap(),
        ..enrichment.capabilities
    };
    let options = Options {
        common: CommonRuntime::default(),
        output: Some(output),
        extension: DiscoveryExtension {
            enrich: true,
            format: Some(OutputFormat::Json),
            input: vec![input],
            no_local_database: true,
            ..DiscoveryExtension::default()
        },
    };
    let review = enrichment.review;
    (options, Enrichment { capabilities, review }, found)
}
#[test]
fn test_cli_citation_format_takes_precedence_over_environment() {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .env("ACORN_CITATION_FORMAT", "invalid")
        .args([
            "-v",
            "--no-local-database",
            "gather",
            "--raw",
            "--resolve",
            "--citation-format",
            "apa",
            "--text",
            "plain-text-without-identifiers",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(!String::from_utf8_lossy(&output.stderr).contains("('invalid' is unsupported format)"));
}
#[test]
fn test_console_format_renders_current_gather_results() {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .args([
            "--offline",
            "--no-local-database",
            "gather",
            "--text",
            "doi:10.1234/example",
            "--format",
            "console",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(report.contains("ACORN gather:"));
    assert!(report.contains("10.1234/example"));
}
#[tokio::test]
async fn test_enrich_asks_a_model_only_on_request() {
    let (_folder, path, notes) = draft();
    let original = read_to_string(&path).unwrap();
    let proposal = json!({"path": "sections.mission", "values": [MISSION], "evidence": EVIDENCE});
    let (base, requests) = model(json!({"proposals": [proposal], "refusal": null})).await;
    let (result, output, without) = gather(&path, &[]).await;
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(without.pointer("/0/assistance"), Some(&json!("not-requested")));
    assert_eq!(without.pointer("/0/changed"), Some(&json!(true)));
    assert!(output.get("summary").is_some());
    assert!(requests.lock().unwrap().is_empty());
    let (result, output, with) = gather(&path, &agent(&base, &notes)).await;
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(with.pointer("/0/report"), without.pointer("/0/report"));
    assert_eq!(with.pointer("/0/assistance/answered/proposals/0/values/0"), Some(&json!(MISSION)));
    assert!(!output.to_string().contains(MISSION));
    assert_eq!(read_to_string(&path).unwrap(), original);
    let sent = requests.lock().unwrap();
    assert_eq!(sent.len(), 1);
    let request = sent.first().unwrap().to_string();
    assert!(request.contains(EVIDENCE) && !request.contains("Private River Draft"));
}
#[tokio::test]
async fn test_enrich_continues_when_the_model_declines() {
    let (_folder, path, notes) = draft();
    let (base, requests) = model(json!({"proposals": [], "refusal": "No"})).await;
    let (result, output, report) = gather(&path, &agent(&base, &notes)).await;
    assert!(result.is_ok(), "{result:?}");
    assert!(output.get("summary").is_some());
    assert!(report.pointer("/0/assistance/unavailable").is_some(), "{report}");
    assert_eq!(requests.lock().unwrap().len(), 1);
}
#[test]
fn test_enrich_keeps_results_when_a_lookup_fails() {
    let (folder, path, _) = draft();
    let mut data = serde_json::from_str::<ResearchActivity>(&read_to_string(&path).unwrap()).unwrap();
    data.contact.affiliation = Some("Not an actual affiliation".to_string());
    write_file(path.clone(), serde_json::to_string_pretty(&data).unwrap()).unwrap();
    let (gathered, found) = (folder.path().join("gathered.json"), folder.path().join("found.json"));
    let output = isolated(&["gather", "--enrich", "--format", "json", "--output"])
        .arg(&gathered)
        .arg("--report")
        .args([&found, &path])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Failed lookups:\n  - ror: "), "{output:?}");
    assert_eq!(read_json(&found).pointer("/0/changed"), Some(&json!(true)));
    assert_eq!(read_json(&gathered).pointer("/summary/inputs"), Some(&json!(1)));
}
#[tokio::test]
async fn test_enrich_refuses_options_that_cannot_be_honored() {
    let (folder, path, notes) = draft();
    let refusal = |arguments: &Gather, offline| Enrichment::from_args(arguments, offline).err().map(|why| why.to_string());
    let (input, report) = (path.display().to_string(), folder.path().join("found.json").display().to_string());
    let other_name = folder.path().join("missing").join("..").join("found.json").display().to_string();
    std::fs::create_dir(folder.path().join("missing")).unwrap();
    let search = ["ACORN", "--osti", "projects", "--enrich", "--report", report.as_str()];
    assert!(refusal(&arguments(&[&input, "--enrich"]), true).unwrap().contains("--offline"));
    for output in [&report, &other_name] {
        let same_file = [input.as_str(), "--enrich", "--report", report.as_str(), "--output", output.as_str()];
        assert!(refusal(&arguments(&same_file), false).unwrap().contains("different files"));
    }
    assert!(refusal(&arguments(&search), false).unwrap().contains("--osti"));
    assert!(refusal(&arguments(&[&input]), true).is_none());
    let (base, requests) = model(json!({"proposals": [], "refusal": "No"})).await;
    let (options, enrichment, _) = request(&path, &agent(&base, &notes));
    let review = |report: Option<PathBuf>| ReviewArgs {
        report,
        ..enrichment.review.clone()
    };
    let hidden = Enrichment {
        review: review(None),
        ..enrichment
    };
    let raw = Options {
        output: None,
        extension: DiscoveryExtension {
            format: Some(OutputFormat::Raw),
            ..options.extension.clone()
        },
        ..options.clone()
    };
    let result = run(raw, None, None, Some(hidden)).await;
    assert!(result.unwrap_err().to_string().contains("Add --report"));
    write_file(folder.path().join("second.json"), read_to_string(&path).unwrap()).unwrap();
    let (result, ..) = gather(folder.path(), &agent(&base, &notes)).await;
    assert!(result.unwrap_err().to_string().contains("2 were gathered"));
    assert!(requests.lock().unwrap().is_empty());
}
#[tokio::test]
async fn test_enrich_reads_changed_evidence_for_each_run() {
    let (_folder, path, notes) = draft();
    let (base, requests) = model(json!({"proposals": [], "refusal": "No"})).await;
    let (options, enrichment, _) = request(&path, &agent(&base, &notes));
    let first = prepare(&options, None, Some(&enrichment)).await.unwrap();
    let same = prepare(&options, None, Some(&enrichment)).await.unwrap();
    assert!(first.fingerprint == same.fingerprint);
    let corrected = "The team now measures snow depth in the hills.";
    write_file(PathBuf::from(&notes), corrected.to_string()).unwrap();
    let second = prepare(&options, None, Some(&enrichment)).await.unwrap();
    assert!(first.fingerprint != second.fingerprint);
    execute(second.value, &options, Some(&enrichment)).await.unwrap();
    let sent = requests.lock().unwrap();
    let request = sent.first().unwrap().to_string();
    assert!(request.contains(corrected) && !request.contains(EVIDENCE));
}
#[tokio::test]
async fn test_enrich_report_replaces_only_an_earlier_report() {
    let (folder, path, _) = draft();
    let original = read_to_string(&path).unwrap();
    let (options, ..) = request(folder.path(), &[]);
    let inside = |name: &str| ReviewArgs {
        evidence: None,
        report: Some(folder.path().join(name)),
    };
    let links = tempdir().unwrap();
    let linked = links.path().join("linked.json");
    std::fs::hard_link(&path, &linked).unwrap();
    let names = ["index.json"].into_iter().chain(cfg!(windows).then_some("INDEX.json")).map(inside);
    let linked = ReviewArgs {
        evidence: None,
        report: Some(linked),
    };
    for review in names.chain([linked]) {
        let replacing = Enrichment {
            review,
            ..request(folder.path(), &[]).1
        };
        let refused = run(options.clone(), None, None, Some(replacing)).await;
        assert!(refused.unwrap_err().to_string().contains("would replace a file"));
        assert_eq!(read_to_string(&path).unwrap(), original);
    }
    let output = options.output.clone().unwrap();
    let inputs = |options: Options, enrichment: Enrichment| async {
        run(options, None, None, Some(enrichment)).await.unwrap();
        read_json(&output).pointer("/summary/inputs").cloned()
    };
    let again = || Enrichment {
        review: inside("found.json"),
        ..request(folder.path(), &[]).1
    };
    let first = inputs(options.clone(), again()).await;
    assert!(folder.path().join("found.json").is_file());
    assert_eq!(first, Some(json!(2)));
    assert_eq!(inputs(options, again()).await, first);
}
#[test]
fn test_enrich_report_target_is_checked_before_any_lookup() {
    let (folder, path, _) = draft();
    let original = read_to_string(&path).unwrap();
    let database = folder.path().join("history.db");
    std::fs::write(&database, "history").unwrap();
    let missing = folder.path().join("missing").join("found.json");
    let journal = folder.path().join("history.db-wal");
    for command in ["gather", "format"] {
        for (report, message) in [
            (&database, "would replace the local database"),
            (&journal, "would replace the local database"),
            (&missing, "Cannot write the enrichment report"),
        ] {
            let output = Command::cargo_bin("acorn")
                .unwrap()
                .env_remove("ACORN_NO_LOCAL_DATABASE")
                .env("ROR_SERVER_HOST", "127.0.0.1:9")
                .arg("--database-path")
                .args([&database, Path::new(command), &path])
                .args(["--enrich", "--report"])
                .arg(report)
                .output()
                .unwrap();
            assert!(!output.status.success());
            assert!(output.stdout.is_empty(), "{output:?}");
            assert!(String::from_utf8_lossy(&output.stderr).contains(message), "{output:?}");
        }
    }
    assert_eq!(read_to_string(&database).unwrap(), "history");
    assert_eq!(read_to_string(&path).unwrap(), original);
    assert!(!journal.exists() && !missing.exists());
}
#[tokio::test]
async fn test_enrich_sources_emits_json_lines_without_rewriting_sources() {
    let (_folder, path, _) = draft();
    let content = read_to_string(&path).unwrap();
    let source = SourceDocument::init()
        .content(content.clone())
        .format("json")
        .source("activity.json")
        .build();
    let (_, enrichment, _) = request(&path, &[]);
    let enriched = SourceDocuments::from(vec![source]).enrich_with(Some(&enrichment.capabilities)).await;
    assert_eq!(enriched.len(), 1);
    let first = enriched.first().unwrap();
    let data = serde_json::from_str::<ResearchActivity>(first.json.as_ref().unwrap()).unwrap();
    assert_eq!(data.meta.technology, vec!["react".to_string()]);
    assert!(first.failures.is_empty() && first.is_changed && first.report.is_some());
    assert_eq!(first.document.content, *first.json.as_ref().unwrap());
    assert_eq!(read_to_string(&path).unwrap(), content);
}
#[test]
fn test_explicit_empty_stdin_fails() {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .args(["--offline", "--no-local-database", "gather", "-"])
        .write_stdin("")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("No content received from standard input"));
}
#[test]
fn test_filter_and_ignore_patterns_compose() {
    let values = vec!["keep.md".to_string(), "skip.md".to_string(), "skip.txt".to_string()];
    let ignore = ["skip".to_string()];
    let filter = [r"[.]md$".to_string()];
    let filters = FilterSet::try_from((ignore.as_slice(), filter.as_slice())).unwrap();
    assert_eq!(expand(&values, &filters, None), vec!["keep.md".to_string()]);
}
#[test]
fn test_gather_persists_project_candidate_and_reports_replay() {
    let database_path = temp_dir().join(format!("acorn-gather-{}.db", nanoid::nanoid!()));
    let run = || {
        Command::cargo_bin("acorn")
            .unwrap()
            .args([
                "--offline",
                "--database-path",
                database_path.to_str().unwrap(),
                "gather",
                "--text",
                "doi:10.1234/example https://orcid.org/0000-0002-2057-9115",
                "--format",
                "json",
            ])
            .output()
            .unwrap()
    };
    let created = run();
    assert!(created.status.success(), "{}", String::from_utf8_lossy(&created.stderr));
    let report: serde_json::Value = serde_json::from_slice(&created.stdout).unwrap();
    assert_eq!(report["summary"]["candidates"]["created"], 1);
    assert_eq!(report["candidates"].as_array().unwrap().len(), 1);
    assert!(report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .any(|check| check["category"] == "link" && check["message"] == "created"));
    let replayed = run();
    assert!(replayed.status.success(), "{}", String::from_utf8_lossy(&replayed.stderr));
    let report: serde_json::Value = serde_json::from_slice(&replayed.stdout).unwrap();
    assert_eq!(report["summary"]["candidates"]["unchanged"], 1);
    assert!(report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .any(|check| check["category"] == "link" && check["message"] == "unchanged"));
}
#[test]
fn test_invalid_citation_format_warns_and_uses_ieee() {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .env("ACORN_CITATION_FORMAT", "invalid")
        .args([
            "-v",
            "--no-local-database",
            "gather",
            "--raw",
            "--resolve",
            "--text",
            "plain-text-without-identifiers",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("IEEE"));
    assert!(stderr.contains("('invalid' is unsupported format)"));
}
#[tokio::test]
async fn test_load_accepts_location() {
    let document = SourceDocument::load(Location::from("10.1234/example"), true).await.unwrap();
    assert_eq!(document.format, "pid");
}
#[test]
fn test_max_depth_limits_directory_expansion() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/gather/depth");
    let input = vec![root.display().to_string()];
    let filters = FilterSet::try_from((&[][..], &[][..])).unwrap();
    assert!(expand(&input, &filters, Some(0)).is_empty());
    assert_eq!(expand(&input, &filters, Some(1)).len(), 1);
    assert_eq!(expand(&input, &filters, Some(2)).len(), 2);
    assert_eq!(expand(&input, &filters, None).len(), 3);
}
#[test]
fn test_osti_conflicts_with_schema_analysis_options() {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .args(["--no-local-database", "gather", "--osti", "projects", "ACORN", "--standard", "rads"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot be used with"));
}
#[test]
fn test_osti_rejects_offline_mode_before_network_access() {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .args(["--offline", "--no-local-database", "gather", "--osti", "projects", "ACORN"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--osti cannot be used with --offline"));
}
#[test]
fn test_piped_stdin_does_not_require_dash() {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .args(["--offline", "--no-local-database", "gather", "--format", "json"])
        .write_stdin("doi:10.1234/example")
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(report.contains(r#""identifier": "10.1234/example""#));
    assert!(report.contains(r#""source": "<stdin>""#));
}
#[test]
fn test_quiet_suppresses_gather_stdout() {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .args([
            "--offline",
            "--no-local-database",
            "gather",
            "--text",
            "doi:10.1234/example",
            "--format",
            "console",
            "--quiet",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(output.stdout.is_empty());
}
#[test]
fn test_raw_format_discovers_rrid_docx_fixture() {
    assert_raw_rrid_fixture("docx");
}
#[test]
fn test_raw_format_discovers_rrid_pdf_fixture() {
    assert_raw_rrid_fixture("pdf");
}
#[test]
fn test_raw_format_normalizes_arxiv_urls() {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .args([
            "--offline",
            "--no-local-database",
            "gather",
            "--text",
            "https://arxiv.org/pdf/2106.09685v2.pdf",
            "--raw",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "arXiv:2106.09685v2\n");
}
#[test]
fn test_raw_format_normalizes_explicit_isni_and_ignores_bare_ambiguity() {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .args([
            "--offline",
            "--no-local-database",
            "gather",
            "--text",
            "ISNI: 0000 0004 9229 9539; 0000 0004 9229 9539",
            "--raw",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "https://isni.org/isni/0000000492299539\n");
}
#[test]
fn test_raw_format_normalizes_rrid_aliases() {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .args([
            "--offline",
            "--no-local-database",
            "gather",
            "--text",
            "RRID:SCR_003512 https://n2t.net/RRID:SCR_003512",
            "--raw",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "RRID:SCR_003512\n");
}
#[test]
fn test_raw_format_prints_only_discovered_identifiers() {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .args([
            "--offline",
            "--no-local-database",
            "gather",
            "--text",
            "doi:10.1234/example https://ror.org/01qz5mb56 doi:10.1234/example",
            "--raw",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "10.1234/example\nhttps://ror.org/01qz5mb56\n");
}
#[test]
fn test_raw_enrichment_prints_only_json_lines() {
    let (folder, path, _) = draft();
    let report = folder.path().join("found.json");
    let output = isolated(&["gather", "--raw", "--enrich", "--report"])
        .args([&report, &path])
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    let lines = text.lines().map(serde_json::from_str::<ResearchActivity>).collect::<Vec<_>>();
    assert!(matches!(lines.as_slice(), [Ok(_)]), "{text}");
    assert!(read_json(&report).pointer("/0/report").is_some());
}
#[test]
fn test_raw_format_silently_returns_nonzero_for_load_failures() {
    let path = temp_dir().join(format!("acorn-invalid-{}.pdf", nanoid::nanoid!()));
    write_file(path.clone(), "not a PDF".to_string()).unwrap();
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .args(["--offline", "--no-local-database", "gather", "--raw", path.to_str().unwrap()])
        .output()
        .unwrap();
    let _ = remove_file(path);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}
#[test]
fn test_scrape_refuses_offline_mode_and_private_addresses() {
    for (mode, message) in [(vec!["--offline"], "unavailable offline"), (vec![], "non-public address")] {
        let output = Command::cargo_bin("acorn")
            .unwrap()
            .args(mode)
            .args([
                "--no-local-database",
                "gather",
                "http://127.0.0.1:9/",
                "--scrape",
                "--selector",
                "title=h1",
            ])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(message),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
#[test]
fn test_terse_format_suppresses_discovery_table() {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .args([
            "-vv",
            "--offline",
            "--no-local-database",
            "gather",
            "--terse",
            "--text",
            "doi:10.1234/example",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("found"));
    assert!(!stdout.contains("ACORN gather:"));
    assert!(!stdout.trim_start().starts_with('{'));
}
#[test]
fn test_verbose_raw_format_writes_load_failures_to_stderr() {
    let path = temp_dir().join(format!("acorn-invalid-{}.pdf", nanoid::nanoid!()));
    write_file(path.clone(), "not a PDF".to_string()).unwrap();
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .args(["-v", "--offline", "--no-local-database", "gather", "--raw", path.to_str().unwrap()])
        .output()
        .unwrap();
    let _ = remove_file(path);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Invalid PDF"));
    assert!(!String::from_utf8_lossy(&output.stderr).contains("ACORN gather:"));
}
