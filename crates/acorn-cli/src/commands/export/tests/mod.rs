//! Tests for the export command
//!
//! This test suite validates the export command functionality including:
//! - Bag format export (BagIt specification)
//! - PowerPoint export with reference template
//! - JSON export (from YAML source)
//! - YAML export (from JSON source)
//! - Markdown export (from JSON source)
//! - PDF export visual snapshots (ignored by default - requires Chromium and Poppler)
//! - Combine flag for multiple files
//!
//! Test artifacts are created in `target/test_artifacts/` and cleaned up
//! automatically via the `TestCleanup` Drop implementation.
//!
//! Tests run in offline mode; PDF visual snapshots remain ignored because they launch an external browser and renderer.
use crate::cli::arguments::{FileFormat, Target};
#[cfg(feature = "pdf")]
use crate::commands::export::pdf::browser_executable;
use crate::commands::export::revealjs::DeckOptions;
use crate::commands::export::{export_schema, run, run_with_import_context, tools, CrosswalkImportOptions};
use crate::test::util::{fixture_path, temp_test_dir, TestCleanup};
#[cfg(feature = "pdf")]
use acorn::io::export::pdf::{configured_browser_executable, initialize_page, render_html_to_pdf, PdfMargins};
#[cfg(feature = "pdf")]
use acorn::util::constants::env::CHROME_PATH;
use acorn_core::util::{encode_toml_value, MimeType};
use acorn_schema::codec::DocumentCodec;
use acorn_schema::pid::raid;
use acorn_schema::standard::datacite;
use acorn_schema::standard::dcat;
use acorn_schema::standard::dublin_core::DublinCoreDocument;
use acorn_schema::standard::invenio;
use acorn_schema::standard::rads::{
    ActivityContributor, ActivityDateType, ActivityOrganization, AgentIdentifier, DatedAgentRole, DatedOrganizationRole, Logbook, ResearchActivity,
    ResearchActivityMetadata, RightsAccess, StructuredRights, TypedActivityDate, TypedIdentifier,
};
use acorn_schema::standard::zon;
use acorn_schema::standard::Standard;
use acorn_schema::validation::Validate;
use acorn_schema::{ContactPoint, OneOrMany, OneOrManyCodec};
use clap_verbosity_flag::Verbosity;
use color_eyre::eyre::eyre;
use color_eyre::eyre::Result;
#[cfg(feature = "pdf")]
use futures::lock::Mutex;
#[cfg(feature = "pdf")]
use std::env::var_os;
#[cfg(feature = "pdf")]
use std::fs::canonicalize;
use std::fs::{copy, create_dir_all, read, read_dir, read_to_string, write};
use std::path::{Path, PathBuf};
#[cfg(feature = "pdf")]
use std::process::Command;
#[cfg(feature = "pdf")]
use which::which;

#[cfg(feature = "pdf")]
mod updates;

const OFFLINE: bool = true;
#[cfg(feature = "pdf")]
static PDF_VISUAL_TEST_LOCK: Mutex<()> = Mutex::new(());
const TEST_THREADS: usize = 4;
#[cfg(feature = "pdf")]
async fn assert_pdf_visual_snapshot(test_name: &str, include_aspect: bool, snapshot: &str) -> Result<()> {
    let _guard = PDF_VISUAL_TEST_LOCK.lock().await;
    let temp_dir = temp_test_dir(test_name);
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source_dir = fixture_path("data/highlight/hecate");
    let test_data_dir = temp_dir.join("data");
    let output_dir = temp_dir.join("output");
    let data_path = test_data_dir.join("index.json");
    let prepared = copy_pdf_fixture(&source_dir, &test_data_dir)
        .and_then(|_| match include_aspect {
            | true => Ok(()),
            | false => remove_aspect(&data_path),
        })
        .and_then(|_| create_dir_all(&output_dir).map_err(|why| eyre!("Create PDF snapshot output directory — {why}")))
        .and_then(|_| pdf_test_browser());
    match prepared {
        | Ok(browser) => run(
            &Some(output_dir.clone()),
            &Some(data_path),
            &None,
            &Some(browser),
            &None,
            &[],
            &[],
            false,
            false,
            &FileFormat::Pdf,
            None,
            &None,
            &None,
            &None,
            &false,
            &false,
            &false,
            &[],
            false,
            false,
            Target::FactSheet,
            None,
            TEST_THREADS,
            &silent(),
            OFFLINE,
        )
        .await
        .and_then(|_| render_first_pdf_page(&output_dir.join("hecate.pdf"), &temp_dir.join(snapshot)))
        .map(|image| {
            let snapshot_name = format!("{snapshot}.png");
            insta::assert_binary_snapshot!(&snapshot_name, image);
        }),
        | Err(why) => Err(why),
    }
}
#[cfg(feature = "pdf")]
fn copy_pdf_fixture(source: &Path, destination: &Path) -> Result<()> {
    create_dir_all(destination)
        .map_err(|why| eyre!("Create PDF snapshot fixture directory — {why}"))
        .and_then(|_| read_dir(source).map_err(|why| eyre!("Read PDF snapshot fixture directory — {why}")))
        .and_then(|entries| {
            entries
                .map(|entry| entry.map_err(|why| eyre!("Read PDF snapshot fixture entry — {why}")))
                .try_for_each(|entry| {
                    entry.and_then(|entry| match entry.path().is_file() {
                        | true => copy(entry.path(), destination.join(entry.file_name()))
                            .map(|_| ())
                            .map_err(|why| eyre!("Copy PDF snapshot fixture entry — {why}")),
                        | false => Ok(()),
                    })
                })
        })
}
fn crosswalk_ready_activity() -> ResearchActivity {
    let orcid = AgentIdentifier::init()
        .value("https://orcid.org/0000-0002-1825-0097".to_string())
        .scheme("ORCID".to_string())
        .scheme_uri("https://orcid.org".to_string())
        .build();
    let contributor = ActivityContributor::init()
        .name("Jane Doe".to_string())
        .identifiers(vec![orcid.clone()])
        .roles(vec![DatedAgentRole::init().agent(orcid).leader(true).contact(true).build()])
        .build();
    let ror = TypedIdentifier::init()
        .value("https://ror.org/01qz5mb56".to_string())
        .scheme("ROR".to_string())
        .scheme_uri("https://ror.org".to_string())
        .build();
    let organization = ActivityOrganization::init()
        .name("Example Repository".to_string())
        .identifiers(vec![ror.clone()])
        .roles(vec![
            DatedOrganizationRole::init()
                .organization(ror.clone())
                .role("Publisher".to_string())
                .start_date("2026-09-17T00:00:00Z".to_string())
                .build(),
            DatedOrganizationRole::init()
                .organization(ror)
                .role("Lead Research Organization".to_string())
                .start_date("2026-09-17T00:00:00Z".to_string())
                .build(),
        ])
        .build();
    ResearchActivity {
        meta: ResearchActivityMetadata {
            identifier: "workflow-crosswalk".to_string(),
            pid: vec!["10.5072/workflow-project".to_string().into()],
            typed_dates: Some(OneOrMany::Many(vec![
                TypedActivityDate::init()
                    .date_type(ActivityDateType::StartDate)
                    .date("2026-09-17T00:00:00Z".to_string())
                    .build(),
                TypedActivityDate::init()
                    .date_type(ActivityDateType::Issued)
                    .date("2026-09-17T00:00:00Z".to_string())
                    .build(),
            ])),
            contributors: Some(OneOrMany::One(contributor)),
            organizations: Some(OneOrMany::One(organization)),
            rights: Some(OneOrMany::One(StructuredRights::init().access(RightsAccess::Open).build())),
            ..ResearchActivityMetadata::default()
        },
        title: "Workflow crosswalk activity".to_string(),
        contact: ContactPoint::init()
            .given_name("Jane".to_string())
            .family_name("Doe".to_string())
            .identifier("https://orcid.org/0000-0002-1825-0097".to_string())
            .organization("Example Repository".to_string())
            .build(),
        ..ResearchActivity::default()
    }
}
#[cfg(feature = "pdf")]
fn pdf_test_browser() -> Result<PathBuf> {
    let configured = var_os(CHROME_PATH).map(PathBuf::from).filter(|path| path.is_file());
    let executable = ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser"]
        .iter()
        .find_map(|name| which(name).ok());
    #[cfg(target_os = "macos")]
    let installed = Some(PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")).filter(|path| path.is_file());
    #[cfg(not(target_os = "macos"))]
    let installed = None;
    configured
        .or(executable)
        .or(installed)
        .ok_or_else(|| eyre!("PDF visual snapshots require CHROME_PATH or an installed Chromium browser"))
}
#[cfg(feature = "pdf")]
fn remove_aspect(path: &Path) -> Result<()> {
    read_to_string(path)
        .map_err(|why| eyre!("Read PDF snapshot research activity — {why}"))
        .and_then(|content| serde_json::from_str::<serde_json::Value>(&content).map_err(|why| eyre!("Parse PDF snapshot research activity — {why}")))
        .map(|mut value| {
            let _removed = value.as_object_mut().and_then(|object| object.remove("aspect"));
            value
        })
        .and_then(|value| serde_json::to_string_pretty(&value).map_err(|why| eyre!("Serialize PDF snapshot research activity — {why}")))
        .and_then(|content| write(path, content).map_err(|why| eyre!("Write PDF snapshot research activity — {why}")))
}
#[cfg(feature = "pdf")]
fn render_first_pdf_page(pdf: &Path, output_prefix: &Path) -> Result<Vec<u8>> {
    which("pdftoppm")
        .map_err(|why| eyre!("Find pdftoppm for PDF visual snapshot — {why}"))
        .and_then(|renderer| {
            Command::new(renderer)
                .args(["-f", "1", "-l", "1", "-singlefile", "-png", "-r", "96"])
                .arg(pdf)
                .arg(output_prefix)
                .status()
                .map_err(|why| eyre!("Render PDF visual snapshot — {why}"))
        })
        .and_then(|status| match status.success() {
            | true => read(output_prefix.with_extension("png")).map_err(|why| eyre!("Read rendered PDF visual snapshot — {why}")),
            | false => Err(eyre!("pdftoppm failed to render PDF visual snapshot with status {status}")),
        })
}
async fn run_structured_export(
    source: &Path,
    output: Option<PathBuf>,
    format: FileFormat,
    from: Option<Standard>,
    to: Option<Standard>,
) -> Result<()> {
    run(
        &output,
        &Some(source.to_path_buf()),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &format,
        None,
        &None,
        &from,
        &to,
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await
}
fn silent() -> Verbosity {
    Verbosity::new(0, 1)
}

#[cfg(feature = "pdf")]
#[tokio::test]
async fn test_browser_executable_prefers_configured_path_offline() -> Result<()> {
    let directory = temp_test_dir("configured-chrome");
    let _cleanup = TestCleanup::new(directory.clone());
    let executable = directory.join("chrome");
    write(&executable, b"browser")?;
    let expected = canonicalize(&executable)?;
    let selected = browser_executable(OFFLINE, Some(&executable)).await?;
    assert_eq!(selected, Some(expected));
    Ok(())
}
#[cfg(feature = "pdf")]
#[test]
fn test_configured_browser_executable_rejects_non_files() {
    let directory = temp_test_dir("invalid-configured-chrome");
    let _cleanup = TestCleanup::new(directory.clone());
    let missing = directory.join("missing-chrome");
    assert!(configured_browser_executable(&missing).is_err_and(|why| why.to_string().contains("is not a file")));
    assert!(configured_browser_executable(&directory).is_err_and(|why| why.to_string().contains("is not a file")));
}
#[tokio::test]
async fn test_export_bag_format() -> Result<()> {
    let temp_dir = temp_test_dir("export_bag");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source_dir = fixture_path("data/valid_project");
    let test_data_dir = temp_dir.join("valid_project");
    create_dir_all(&test_data_dir)?;
    for entry in read_dir(&source_dir)? {
        let entry = entry?;
        let dest = test_data_dir.join(entry.file_name());
        if entry.path().is_file() {
            copy(entry.path(), &dest)?;
        }
    }
    let output_dir = temp_dir.join("output");
    create_dir_all(&output_dir)?;
    let result = run(
        &Some(output_dir.clone()),
        &Some(test_data_dir),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Bag,
        None,
        &None,
        &None,
        &None,
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await;
    let _ = result;
    Ok(())
}
#[tokio::test]
async fn test_export_ckan_crosswalk_strict_rejects_losses_before_writing() -> Result<()> {
    let temp_dir = temp_test_dir("export_ckan_crosswalk_strict_rejects_losses_before_writing");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = temp_dir.join("package.json");
    copy(fixture_path("schema/ckan/0sbdv-gh024.json"), &source)?;
    let output = temp_dir.join("strict");
    create_dir_all(&output)?;
    let result = run(
        &Some(output.clone()),
        &Some(source),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Json,
        None,
        &None,
        &Some(Standard::Ckan),
        &Some(Standard::Dcat),
        &false,
        &false,
        &false,
        &[],
        false,
        true,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await;
    assert!(result.is_err());
    assert!(!output.join("package.json").exists());
    Ok(())
}
#[tokio::test]
async fn test_export_crosswalk_datacite_to_dublin_core_turtle() -> Result<()> {
    let temp_dir = temp_test_dir("export_crosswalk_datacite_to_dublin_core_turtle");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let output_dir = temp_dir.join("output");
    create_dir_all(&output_dir)?;
    let source = fixture_path("schema/datacite.json");
    run(
        &Some(output_dir.clone()),
        &Some(source),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Turtle,
        None,
        &None,
        &Some(Standard::Datacite),
        &Some(Standard::DublinCore),
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await?;
    let content = read_to_string(output_dir.join("datacite.ttl"))?;
    assert!(DublinCoreDocument::decode(&content, &MimeType::Turtle).is_ok());
    Ok(())
}
#[ignore = "Only works on Windows?"]
#[tokio::test]
async fn test_export_crosswalk_datacite_to_invenio() -> Result<()> {
    let temp_dir = temp_test_dir("export_crosswalk_datacite_to_invenio");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let test_data_dir = temp_dir.join("data");
    create_dir_all(&test_data_dir)?;
    let output_dir = temp_dir.join("output");
    create_dir_all(&output_dir)?;
    let source = fixture_path("schema/datacite.json");
    let dest = test_data_dir.join("datacite.json");
    copy(&source, &dest)?;
    let result = run(
        &Some(output_dir.clone()),
        &Some(dest.clone()),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Json,
        None,
        &None,
        &Some(Standard::Datacite),
        &Some(Standard::Invenio),
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await;
    assert!(result.is_ok(), "Crosswalk from DataCite to Invenio should succeed");
    let output_content = read_to_string(output_dir.join("datacite.json"))?;
    let parsed: Vec<invenio::Record> = serde_json::from_str(&output_content)?;
    assert!(!parsed.is_empty(), "Expected at least one Invenio record in output");
    Ok(())
}
#[tokio::test]
async fn test_export_crosswalk_dublin_core_to_rad_requires_explicit_context() -> Result<()> {
    let temp_dir = temp_test_dir("export_crosswalk_dublin_core_to_rad_requires_explicit_context");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = temp_dir.join("dataset.ttl");
    write(
        &source,
        "@prefix dcterms: <http://purl.org/dc/terms/> .\n<https://example.org/dataset> dcterms:title \"Imported dataset\" .\n",
    )?;
    let missing_output = temp_dir.join("missing");
    create_dir_all(&missing_output)?;
    let missing = run(
        &Some(missing_output),
        &Some(source.clone()),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Json,
        None,
        &None,
        &Some(Standard::DublinCore),
        &Some(Standard::ResearchActivityData),
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await;
    assert!(missing.is_err_and(|error| error.to_string().contains("options.identifier")));
    let contact = temp_dir.join("contact.json");
    write(&contact, serde_json::to_string_pretty(&ContactPoint::default())?)?;
    let output = temp_dir.join("output");
    create_dir_all(&output)?;
    run_with_import_context(
        &Some(output.clone()),
        &Some(source),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Json,
        None,
        &None,
        &Some(Standard::DublinCore),
        &Some(Standard::ResearchActivityData),
        &None,
        Some(contact.as_path()),
        Some("dublin-core-import"),
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        false,
        &DeckOptions::default(),
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await?;
    let activity: ResearchActivity = serde_json::from_str(&read_to_string(output.join("dataset.json"))?)?;
    assert_eq!(activity.meta.identifier, "dublin-core-import");
    assert_eq!(activity.title, "Imported dataset");
    Ok(())
}
#[test]
fn test_export_crosswalk_import_options_loads_acre_defaults_and_cli_overrides() -> Result<()> {
    let temp_dir = temp_test_dir("crosswalk_import_options_loads_acre_defaults_and_cli_overrides");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let contact = temp_dir.join("contact.json");
    let config = temp_dir.join(".acorn.json");
    write(&contact, serde_json::to_string_pretty(&ContactPoint::default())?)?;
    write(
        &config,
        r#"{"options":{"crosswalk":{"contact":"contact.json","localIdentifier":"configured-import"}}}"#,
    )?;
    let configured = CrosswalkImportOptions::load(&Some(config.clone()), None, None)?;
    assert!(configured.contact.is_some());
    assert_eq!(configured.identifier.as_deref(), Some("configured-import"));
    let overridden = CrosswalkImportOptions::load(&Some(config), Some(contact.as_path()), Some("cli-import"))?;
    assert!(overridden.contact.is_some());
    assert_eq!(overridden.identifier.as_deref(), Some("cli-import"));
    Ok(())
}
#[test]
fn test_export_crosswalk_import_options_loads_toml_contact() -> Result<()> {
    let temp_dir = temp_test_dir("crosswalk_import_options_loads_toml_contact");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let contact = temp_dir.join("contact.toml");
    let expected = serde_json::to_value(ContactPoint::default())?;
    let content = encode_toml_value(&expected).map_err(|why| eyre!(why))?;
    write(&contact, content)?;
    let loaded = CrosswalkImportOptions::load(&None, Some(contact.as_path()), None)?;
    assert_eq!(loaded.contact.map(serde_json::to_value).transpose()?, Some(expected));
    write(&contact, "email = [\n")?;
    let error = CrosswalkImportOptions::load(&None, Some(contact.as_path()), None).expect_err("invalid TOML contact should fail");
    assert!(error.to_string().contains("Parse crosswalk contact TOML"), "{error}");
    Ok(())
}
#[ignore = "Only works on Windows?"]
#[tokio::test]
async fn test_export_crosswalk_infer_source_to_datacite() -> Result<()> {
    let temp_dir = temp_test_dir("export_crosswalk_infer_source_to_datacite");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let test_data_dir = temp_dir.join("data");
    create_dir_all(&test_data_dir)?;
    let output_dir = temp_dir.join("output");
    create_dir_all(&output_dir)?;
    let dest = test_data_dir.join("invenio.json");
    let source = serde_json::json!([
        {
            "id": "invenio-infer-001",
            "metadata": {
                "title": "Inferred Invenio Record",
                "publication_date": "2024-01-01",
                "description": "Test record for schema inference"
            }
        }
    ]);
    write(&dest, serde_json::to_string_pretty(&source)?)?;
    let result = run(
        &Some(output_dir.clone()),
        &Some(dest.clone()),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Json,
        None,
        &None,
        &None,
        &Some(Standard::Datacite),
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await;
    assert!(result.is_ok(), "Crosswalk with inferred source to DataCite should succeed");
    let output_content = read_to_string(output_dir.join("invenio.json"))?;
    let parsed: Vec<datacite::Record> = serde_json::from_str(&output_content)?;
    assert!(!parsed.is_empty(), "Expected at least one DataCite record in output");
    Ok(())
}
#[tokio::test]
async fn test_export_crosswalk_infers_zon_input_and_writes_zonf() -> Result<()> {
    let temp_dir = temp_test_dir("export_crosswalk_zon");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = temp_dir.join("activity.zonf");
    write(&source, zon::encode(&crosswalk_ready_activity())?)?;
    let output = temp_dir.join("datacite");
    create_dir_all(&output)?;
    run(
        &Some(output.clone()),
        &Some(source),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Zon,
        None,
        &None,
        &None,
        &Some(Standard::Datacite),
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await?;
    let encoded = read_to_string(output.join("activity.zonf"))?;
    let record: OneOrMany<datacite::Record> = zon::decode(&encoded)?;
    assert!(record.first().is_some_and(|record| record.validate_deposit_ready().is_ok()));
    Ok(())
}
#[tokio::test]
async fn test_export_crosswalk_rad_workflows() -> Result<()> {
    let temp_dir = temp_test_dir("export_crosswalk_rad_workflows");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = temp_dir.join("activity.json");
    write(&source, serde_json::to_string_pretty(&crosswalk_ready_activity())?)?;
    let datacite_output = temp_dir.join("datacite");
    create_dir_all(&datacite_output)?;
    run(
        &Some(datacite_output.clone()),
        &Some(source.clone()),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Json,
        None,
        &None,
        &None,
        &Some(Standard::Datacite),
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await?;
    let record: datacite::Record = serde_json::from_str(&read_to_string(datacite_output.join("activity.json"))?)?;
    assert!(record.validate_deposit_ready().is_ok());
    assert_eq!(
        record.attributes.resource_types.and_then(|types| types.resource_type_general),
        Some(datacite::ResourceTypeGeneral::Project)
    );
    let raid_output = temp_dir.join("raid");
    create_dir_all(&raid_output)?;
    run(
        &Some(raid_output.clone()),
        &Some(source),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Json,
        None,
        &None,
        &Some(Standard::ResearchActivityData),
        &Some(Standard::Raid),
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await?;
    let metadata: raid::Metadata = serde_json::from_str(&read_to_string(raid_output.join("activity.json"))?)?;
    assert!(metadata.validate().is_ok());
    let raid_source = raid_output.join("activity.json");
    let rad_output = temp_dir.join("rad");
    create_dir_all(&rad_output)?;
    let import = run(
        &Some(rad_output.clone()),
        &Some(raid_source),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Json,
        None,
        &None,
        &None,
        &Some(Standard::ResearchActivityData),
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await;
    assert!(import.is_err_and(|error| error.to_string().contains("options.contact")));
    assert!(!rad_output.join("activity.json").exists());
    Ok(())
}
#[tokio::test]
async fn test_export_crosswalk_strict_rejects_losses_before_writing() -> Result<()> {
    let temp_dir = temp_test_dir("export_crosswalk_strict_rejects_losses_before_writing");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = temp_dir.join("activity.json");
    write(&source, serde_json::to_string_pretty(&crosswalk_ready_activity())?)?;
    let output = temp_dir.join("strict");
    create_dir_all(&output)?;
    let result = run(
        &Some(output.clone()),
        &Some(source),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Json,
        None,
        &None,
        &Some(Standard::ResearchActivityData),
        &Some(Standard::Datacite),
        &false,
        &false,
        &false,
        &[],
        false,
        true,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await;
    assert!(result.is_err());
    assert!(!output.join("activity.json").exists());
    Ok(())
}
#[tokio::test]
async fn test_export_crosswalk_strict_reports_unlisted_raid_keywords() -> Result<()> {
    let temp_dir = temp_test_dir("export_crosswalk_strict_reports_unlisted_raid_keywords");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = temp_dir.join("activity.json");
    let mut losses = Vec::new();
    for keyword in ["machine-learning", "workflow"] {
        let ready = crosswalk_ready_activity();
        let meta = serde_json::from_value(serde_json::json!({
            "identifier": "strict-raid",
            "raid": {
                "id": "https://raid.org/10.5072/raid-strict",
                "owner": { "id": "https://ror.org/01qz5mb56", "servicePoint": 20000003 },
                "registrationAgency": { "id": "https://ror.org/038sjwq14" },
                "raidAgencyUrl": "https://raid.org/",
                "license": "CC0-1.0",
                "version": 1
            },
            "rights": "open",
            "keywords": keyword,
            "typedDates": [{ "dateType": "StartDate", "date": "2026-09-17T00:00:00Z" }],
            "contributors": &ready.meta.contributors,
        }))?;
        let activity = ResearchActivity { meta, ..ready };
        write(&source, serde_json::to_string_pretty(&activity)?)?;
        let output = temp_dir.join(keyword);
        create_dir_all(&output)?;
        let result = run(
            &Some(output.clone()),
            &Some(source.clone()),
            &None,
            &None,
            &None,
            &[],
            &[],
            false,
            false,
            &FileFormat::Json,
            None,
            &None,
            &Some(Standard::ResearchActivityData),
            &Some(Standard::Raid),
            &false,
            &false,
            &false,
            &[],
            false,
            true,
            Target::FactSheet,
            None,
            TEST_THREADS,
            &silent(),
            OFFLINE,
        )
        .await;
        let message = result.expect_err("RAiD has no field for the contact").to_string();
        let count = message.split_whitespace().find_map(|word| word.parse::<usize>().ok());
        losses.push(count.expect("number of reported losses"));
        assert!(!output.join("activity.json").exists(), "{keyword}");
    }
    let expected = losses.first().map(|count| count + 1);
    assert_eq!(losses.last().copied(), expected, "RAiD lists a subject only for the first keyword");
    Ok(())
}
#[tokio::test]
async fn test_export_json_array_to_json_lines() -> Result<()> {
    let temp_dir = temp_test_dir("export_json_array_to_json_lines");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let json_lines = read_to_string(fixture_path("jsonl/rad-batch.jsonl"))?;
    let activities = OneOrMany::<ResearchActivity>::parse(&json_lines, MimeType::JsonLines)
        .map_err(|why| eyre!(why.to_string()))?
        .into_vec();
    let source = temp_dir.join("activities.json");
    write(&source, serde_json::to_string(&activities)?)?;
    run_structured_export(&source, None, FileFormat::JsonLines, None, None).await?;
    let output = read_to_string(temp_dir.join("activities.jsonl"))?;
    let parsed = OneOrMany::<ResearchActivity>::parse(&output, MimeType::JsonLines).map_err(|why| eyre!(why.to_string()))?;
    let identifiers = parsed.iter().map(|activity| activity.meta.identifier.as_str()).collect::<Vec<_>>();
    assert_eq!(identifiers, ["batch-one", "batch-two"]);
    assert!(output.ends_with('\n'));
    Ok(())
}
#[tokio::test]
async fn test_export_json_format() -> Result<()> {
    let temp_dir = temp_test_dir("export_json");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = fixture_path("data/valid_project/index.json");
    let test_data_dir = temp_dir.join("data");
    create_dir_all(&test_data_dir)?;
    let dest = test_data_dir.join("index.yaml");
    let content = read_to_string(&source)?;
    let json: serde_json::Value = serde_json::from_str(&content)?;
    let yaml_content = serde_norway::to_string(&json)?;
    write(&dest, yaml_content)?;
    let result = run(
        &None,
        &Some(test_data_dir.clone()),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Json,
        None,
        &None,
        &None,
        &None,
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await;
    assert!(result.is_ok(), "Export to JSON format should succeed");
    let json_file = test_data_dir.join("index.json");
    assert!(json_file.exists(), "JSON file should be created");
    Ok(())
}
#[tokio::test]
async fn test_export_json_lines_alias_uses_canonical_extension() -> Result<()> {
    let temp_dir = temp_test_dir("export_json_lines_alias");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = temp_dir.join("activities.ndjson");
    copy(fixture_path("jsonl/rad-batch.jsonl"), &source)?;
    run_structured_export(&source, None, FileFormat::JsonLines, None, None).await?;
    let output_path = temp_dir.join("activities.jsonl");
    let output = read_to_string(output_path)?;
    let parsed = OneOrMany::<ResearchActivity>::parse(&output, MimeType::JsonLines).map_err(|why| eyre!(why.to_string()))?;
    assert_eq!(parsed.len(), 2);
    Ok(())
}
#[tokio::test]
async fn test_export_json_lines_canonical_source_is_a_no_op() -> Result<()> {
    let temp_dir = temp_test_dir("export_json_lines_no_op");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = temp_dir.join("activities.jsonl");
    let expected = read_to_string(fixture_path("jsonl/rad-batch.jsonl"))?;
    write(&source, &expected)?;
    run_structured_export(&source, None, FileFormat::JsonLines, None, None).await?;
    assert_eq!(read_to_string(source)?, expected);
    Ok(())
}
#[tokio::test]
async fn test_export_json_lines_crosswalk_preserves_batch() -> Result<()> {
    let temp_dir = temp_test_dir("export_json_lines_crosswalk");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = temp_dir.join("records.ndjson");
    let output_dir = temp_dir.join("output");
    create_dir_all(&output_dir)?;
    copy(fixture_path("jsonl/datacite-batch.ndjson"), &source)?;
    run_structured_export(&source, Some(output_dir.clone()), FileFormat::JsonLines, None, Some(Standard::Dcat)).await?;
    let output = read_to_string(output_dir.join("records.jsonl"))?;
    let parsed = OneOrMany::<dcat::Dataset>::parse(&output, MimeType::JsonLines).map_err(|why| eyre!(why.to_string()))?;
    assert_eq!(parsed.len(), 2);
    assert!(output.ends_with('\n'));
    Ok(())
}
#[tokio::test]
async fn test_export_json_lines_to_existing_batch_formats() -> Result<()> {
    let temp_dir = temp_test_dir("export_json_lines_to_batches");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = temp_dir.join("activities.jsonl");
    copy(fixture_path("jsonl/rad-batch.jsonl"), &source)?;
    for (format, mime, extension) in [
        (FileFormat::Json, MimeType::Json, "json"),
        (FileFormat::Yaml, MimeType::Yaml, "yaml"),
        (FileFormat::Zon, MimeType::Zon, "zonf"),
    ] {
        run_structured_export(&source, None, format, None, None).await?;
        let output = read_to_string(temp_dir.join(format!("activities.{extension}")))?;
        let parsed = OneOrMany::<ResearchActivity>::parse(&output, mime).map_err(|why| eyre!(why.to_string()))?;
        let identifiers = parsed.iter().map(|activity| activity.meta.identifier.as_str()).collect::<Vec<_>>();
        assert_eq!(identifiers, ["batch-one", "batch-two"]);
    }
    Ok(())
}
#[tokio::test]
async fn test_export_markdown_format() -> Result<()> {
    let temp_dir = temp_test_dir("export_markdown");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = fixture_path("data/valid_project/index.json");
    let test_data_dir = temp_dir.join("data");
    create_dir_all(&test_data_dir)?;
    let dest = test_data_dir.join("index.json");
    copy(&source, &dest)?;
    let result = run(
        &None,
        &Some(test_data_dir.clone()),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Markdown,
        None,
        &None,
        &None,
        &None,
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await;
    assert!(result.is_ok(), "Export to Markdown format should succeed");
    let markdown_file = test_data_dir.join("index.md");
    assert!(markdown_file.exists(), "Markdown file should be created");
    let markdown_content = read_to_string(&markdown_file)?;
    assert!(!markdown_content.trim().is_empty(), "Markdown file should not be empty");
    let source_content = read_to_string(&source)?;
    let source_json: serde_json::Value = serde_json::from_str(&source_content)?;
    let title = source_json.get("title").and_then(serde_json::Value::as_str).unwrap_or_default();
    assert!(!title.is_empty(), "Fixture title should not be empty");
    let expected_h1 = format!("# {title}");
    let expected_h2 = format!("## {title}");
    let has_markdown_title = markdown_content
        .lines()
        .map(str::trim)
        .any(|line| line == expected_h1 || line == expected_h2);
    assert!(has_markdown_title, "Markdown should include a heading with the exported title");
    Ok(())
}
#[tokio::test]
async fn test_export_offline_rejects_remote_merge_request() {
    let result = run(
        &None,
        &Some(fixture_path("data/valid_project")),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Json,
        None,
        &None,
        &None,
        &None,
        &false,
        &true,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await;
    assert!(result.is_err_and(|why| why.to_string().contains("remote merge request")));
}
#[cfg(feature = "pdf")]
#[tokio::test]
#[ignore = "Requires installed Chromium"]
async fn test_export_pdf_rejects_unavailable_images_before_replacing_output() {
    let _guard = PDF_VISUAL_TEST_LOCK.lock().await;
    let browser = pdf_test_browser().expect("installed test browser");
    let session = initialize_page(true, Some(&browser)).await.expect("PDF session");
    let directory = temp_test_dir("pdf-image-readiness");
    let _cleanup = TestCleanup::new(directory.clone());
    let output = directory.join("image.pdf");
    write(&output, b"previous artifact").expect("existing output fixture");
    let missing = render_html_to_pdf(
        session.page(),
        "<img src=\"data:image/png;base64,broken\">",
        &output,
        PdfMargins::Stylesheet,
    )
    .await;
    assert!(missing
        .expect_err("broken image must fail")
        .to_string()
        .contains("images could not be loaded"));
    assert_eq!(read(&output).expect("preserved output"), b"previous artifact");
    let valid = "<img src=\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12'%3E%3Crect width='12' height='12' fill='green'/%3E%3C/svg%3E\">";
    render_html_to_pdf(session.page(), valid, &output, PdfMargins::Stylesheet)
        .await
        .expect("decoded image PDF");
    assert!(read(&output).expect("generated PDF").starts_with(b"%PDF-"));
    session.close().await;
}
#[cfg(feature = "pdf")]
#[tokio::test]
#[ignore = "Requires Chromium and pdftoppm for PDF visual snapshots"]
async fn test_export_pdf_with_aspect_visual_snapshot() -> Result<()> {
    assert_pdf_visual_snapshot("export-pdf-with-aspect", true, "pdf-export-with-aspect").await
}
#[cfg(feature = "pdf")]
#[tokio::test]
#[ignore = "Requires Chromium and pdftoppm for PDF visual snapshots"]
async fn test_export_pdf_without_aspect_visual_snapshot() -> Result<()> {
    assert_pdf_visual_snapshot("export-pdf-without-aspect", false, "pdf-export-without-aspect").await
}
#[tokio::test]
async fn test_export_powerpoint_format() -> Result<()> {
    let temp_dir = temp_test_dir("export_powerpoint");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source_dir = fixture_path("data/highlight/hecate");
    let test_data_dir = temp_dir.join("data");
    create_dir_all(&test_data_dir)?;
    let source = source_dir.join("index.json");
    let dest = test_data_dir.join("index.json");
    copy(&source, &dest)?;
    copy(source_dir.join("00.png"), test_data_dir.join("00.png"))?;
    let reference_source = fixture_path("data/highlight/reference.pptx");
    let reference_dest = test_data_dir.join("reference.pptx");
    copy(&reference_source, &reference_dest)?;
    let output_dir = temp_dir.join("output");
    create_dir_all(&output_dir)?;
    let result = run(
        &Some(output_dir.clone()),
        &Some(test_data_dir.clone()),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Powerpoint,
        None,
        &Some(PathBuf::from("reference.pptx")),
        &None,
        &None,
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await;
    assert!(result.is_ok(), "Export to PowerPoint format should succeed: {result:?}");
    let pptx_files: Vec<_> = read_dir(&output_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().and_then(|s| s.to_str()).map(|s| s == "pptx").unwrap_or(false))
        .collect();
    assert!(!pptx_files.is_empty(), "PowerPoint file should be created");
    Ok(())
}
#[test]
fn test_export_tools_writes_native_catalog_and_refuses_overwrite() {
    let destination = temp_test_dir("export-tools");
    let _cleanup = TestCleanup::new(destination.clone());
    tools(Some(&destination), false).expect("export tools");
    let content = read_to_string(destination.join("tools.json")).expect("read tools");
    let catalog = serde_json::from_str::<serde_json::Value>(&content).expect("parse tools");
    assert!(catalog
        .as_array()
        .is_some_and(|tools| { !tools.is_empty() && tools.iter().all(|tool| tool.get("parameters").is_some()) }));
    assert!(tools(Some(&destination), false).is_err());
}
#[tokio::test]
async fn test_export_updates_writes_filtered_markdown_and_docx() -> Result<()> {
    let directory = temp_test_dir("export-updates");
    let _cleanup = TestCleanup::new(directory.clone());
    let source = directory.join("activity.json");
    let output = directory.join("output");
    let activity = ResearchActivity {
        logbook: Some(
            Logbook::init()
                .entries(vec![
                    acorn_schema::standard::rads::ActivityEntry::init()
                        .identifier("included")
                        .project_id("example-project")
                        .timestamp("2026-09-01T12:00:00Z")
                        .category("infrastructure")
                        .state("completed")
                        .summary("Included update")
                        .build()
                        .into(),
                    acorn_schema::standard::rads::ActivityEntry::init()
                        .identifier("excluded")
                        .project_id("example-project")
                        .timestamp("2026-08-01T12:00:00Z")
                        .category("software")
                        .state("completed")
                        .summary("Excluded update")
                        .build()
                        .into(),
                ])
                .build(),
        ),
        ..ResearchActivity::default()
    };
    write(&source, serde_json::to_string_pretty(&activity)?)?;
    for format in [FileFormat::Markdown, FileFormat::Docx] {
        run(
            &Some(output.clone()),
            &Some(source.clone()),
            &None,
            &None,
            &None,
            &[],
            &[],
            false,
            false,
            &format,
            None,
            &None,
            &None,
            &None,
            &false,
            &false,
            &false,
            &[],
            false,
            false,
            Target::Updates,
            Some("2026-09-01T00:00:00Z"),
            TEST_THREADS,
            &silent(),
            OFFLINE,
        )
        .await?;
    }
    let stem = "some-research-project-updates-2026-09-01T00-00-00Z";
    let markdown = read_to_string(output.join(format!("{stem}.md")))?;
    assert!(markdown.contains("Included update"));
    assert!(!markdown.contains("Excluded update"));
    let docx = read(output.join(format!("{stem}.docx")))?;
    assert!(docx.starts_with(b"PK"));
    Ok(())
}
#[tokio::test]
async fn test_export_with_combine_flag() -> Result<()> {
    let temp_dir = temp_test_dir("export_combine");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let test_data_dir = temp_dir.join("data");
    create_dir_all(&test_data_dir)?;
    for (i, fixture) in ["data/valid_project/index.json", "data/valid_highlight/index.json"].iter().enumerate() {
        let source = fixture_path(fixture);
        let dest = test_data_dir.join(format!("file_{}.json", i));
        copy(&source, &dest)?;
    }
    let output_dir = temp_dir.join("output");
    create_dir_all(&output_dir)?;
    let result = run(
        &Some(output_dir.clone()),
        &Some(test_data_dir),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Json,
        None,
        &None,
        &None,
        &None,
        &true,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await;
    assert!(result.is_ok(), "Export with combine flag should succeed");
    Ok(())
}
#[tokio::test]
async fn test_export_yaml_format() -> Result<()> {
    let temp_dir = temp_test_dir("export_yaml");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = fixture_path("data/valid_project/index.json");
    let test_data_dir = temp_dir.join("data");
    create_dir_all(&test_data_dir)?;
    let dest = test_data_dir.join("index.json");
    copy(&source, &dest)?;
    let result = run(
        &None,
        &Some(test_data_dir.clone()),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Yaml,
        None,
        &None,
        &None,
        &None,
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await;
    assert!(result.is_ok(), "Export to YAML format should succeed");
    let yaml_file = test_data_dir.join("index.yaml");
    assert!(yaml_file.exists(), "YAML file should be created");
    Ok(())
}
#[tokio::test]
async fn test_export_zon_format_uses_zonf_extension() -> Result<()> {
    let temp_dir = temp_test_dir("export_zon");
    let _cleanup = TestCleanup::new(temp_dir.clone());
    let source = fixture_path("data/valid_project/index.json");
    let test_data_dir = temp_dir.join("data");
    create_dir_all(&test_data_dir)?;
    copy(&source, test_data_dir.join("index.json"))?;
    let result = run(
        &None,
        &Some(test_data_dir.clone()),
        &None,
        &None,
        &None,
        &[],
        &[],
        false,
        false,
        &FileFormat::Zon,
        None,
        &None,
        &None,
        &None,
        &false,
        &false,
        &false,
        &[],
        false,
        false,
        Target::FactSheet,
        None,
        TEST_THREADS,
        &silent(),
        OFFLINE,
    )
    .await;
    assert!(result.is_ok(), "Export to ZON format should succeed");
    let zon_file = test_data_dir.join("index.zonf");
    assert!(zon_file.exists(), "ZON file should use the .zonf extension");
    let encoded = read_to_string(zon_file)?;
    assert!(zon::decode_value(&encoded).is_ok());
    Ok(())
}
#[test]
fn test_schema_export_covers_every_modeled_standard_in_json_and_yaml() {
    let standards = [
        Standard::Czml,
        Standard::ApplicationConfigurationResearchEnablement,
        Standard::CitationFileFormat,
        Standard::Ckan,
        Standard::Datacite,
        Standard::Dcat,
        Standard::Document,
        Standard::DublinCore,
        Standard::Huwise,
        Standard::Invenio,
        Standard::Kitfile,
        Standard::ModelKit,
        Standard::Raid,
        Standard::ResearchActivityData,
        Standard::Text,
    ];
    for standard in standards {
        let json = export_schema(standard, &FileFormat::Json).expect("JSON schema");
        let yaml = export_schema(standard, &FileFormat::Yaml).expect("YAML schema");
        assert!(serde_json::from_str::<serde_json::Value>(&json).is_ok());
        assert!(serde_norway::from_str::<serde_json::Value>(&yaml).is_ok());
        assert_eq!(json, export_schema(standard, &FileFormat::Json).expect("deterministic JSON schema"));
    }
}
#[test]
fn test_schema_export_rejects_unmodeled_and_artifact_formats() {
    let oci = export_schema(Standard::Oci, &FileFormat::Json).expect_err("OCI has no single schema");
    assert!(oci.to_string().contains("OCI checking has no single generated schema"));
    assert!(export_schema(Standard::ResearchActivityData, &FileFormat::Pdf).is_err());
}
