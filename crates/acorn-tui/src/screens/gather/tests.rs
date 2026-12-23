use super::*;
use acorn::io::{
    database::{
        schema::{IdentifierRow, ResearchActivityRow},
        Row,
    },
    standard_project_folder,
};
use core::time::Duration;
use crossterm::event::KeyEvent;
use ratatui::{backend::TestBackend, Terminal};
use std::{
    env::temp_dir,
    fs::remove_file,
    io::{Read, Write},
    net::TcpListener,
    time::Instant,
};

#[test]
fn test_cancelled_gather_persists_nothing() {
    let (path, options) = database("gather-tui-cancel-test");
    let output = block_on(gather("doi:10.1234/cancelled", &options, &AtomicBool::new(true)));
    assert_eq!(output.discoveries.len(), 1);
    assert!(output.checks.is_empty());
    assert!(!path.exists());
}
#[test]
fn test_clear_cancels_a_running_gather() {
    let mut app = App::with_options(Screen::Gather, disabled_database());
    let (sender, receiver) = mpsc::channel();
    let cancelled = Arc::new(AtomicBool::new(false));
    app.gather_local = Some(LocalGather {
        cancelled: Arc::clone(&cancelled),
        receiver,
    });
    handle_event(&mut app, press(KeyCode::Char('l'), KeyModifiers::CONTROL));
    assert!(cancelled.load(Ordering::SeqCst));
    assert!(sender.send(GatherOutput::failed("late")).is_err());
    poll(&mut app);
    assert!(app.gather.checks.is_empty());
}
#[test]
fn test_enter_gathers_on_a_worker_thread() {
    let mut app = App::with_options(Screen::Gather, disabled_database());
    app.gather.input = "doi:10.1234/example".to_string();
    handle_event(&mut app, press(KeyCode::Enter, KeyModifiers::NONE));
    assert!(app.gather_local.is_some());
    assert!(app.gather.discoveries.is_empty());
    let deadline = Instant::now() + Duration::from_secs(30);
    while app.gather_local.is_some() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
        poll(&mut app);
    }
    assert_eq!(app.gather.input_count, 1);
    assert_eq!(app.gather.discoveries.len(), 1);
}
#[test]
fn test_gather_discovers_identifiers_from_text() {
    let output = run("doi:10.1234/example https://ror.org/01qz5mb56", &disabled_database());
    assert_eq!(output.checks.len(), 0);
    assert_eq!(output.discoveries.len(), 2);
}
#[test]
fn test_gather_loads_remote_input() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let _ = stream.read(&mut [0; 4096]).unwrap();
        let body = "cites doi:10.1234/remote";
        let head = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(format!("{head}{body}").as_bytes()).unwrap();
    });
    let url = format!("http://{address}/page.txt");
    let output = run(&url, &disabled_database());
    server.join().unwrap();
    assert!(output.checks.is_empty(), "{:?}", output.checks);
    assert_eq!(output.discoveries[0].identifier, "10.1234/remote");
    assert_eq!(output.discoveries[0].source, url);
}
#[test]
fn test_gather_persists_the_records_that_the_command_line_stores() {
    let input = "doi:10.1234/persisted https://orcid.org/0000-0002-2057-9115";
    let (path, options) = database("gather-tui-test");
    let (expected_path, _) = database("gather-cli-test");
    let output = run(input, &options);
    let documents = block_on(load_input(input, true));
    let records = Records::from(documents.into_iter().map(Result::unwrap).collect::<Vec<_>>());
    let _ = records.admit(VocabularyFuzzyMode::default(), &Some(expected_path.clone()));
    let stored = |path: &PathBuf| {
        let rows = IdentifierRow::default().select_all(Some(path.clone())).unwrap_or_default();
        let candidates = ResearchActivityRow::default().select_all(Some(path.clone())).unwrap_or_default();
        let identifiers = rows.into_iter().map(|row| (row.identifier, row.source)).collect::<Vec<_>>();
        (identifiers, candidates.into_iter().map(|row| row.rad_json).collect::<Vec<_>>())
    };
    let (identifiers, candidates) = stored(&path);
    assert!(output.checks.is_empty(), "{:?}", output.checks);
    assert_eq!((identifiers.len(), candidates.len()), (2, 1));
    assert_eq!((identifiers, candidates), stored(&expected_path));
    [path, expected_path].into_iter().for_each(|path| {
        let _ = remove_file(path);
    });
}
#[test]
fn test_gather_reads_docx_input() {
    let output = run("../../tests/fixtures/acorn.docx", &disabled_database());
    assert!(output.checks.is_empty());
    assert_eq!(output.input_count, 1);
}
#[test]
fn test_input_values_preserve_text_and_split_explicit_inputs() {
    assert_eq!(input_values("ordinary text value"), vec!["ordinary text value"]);
    assert_eq!(
        input_values("doi:10.1234/first https://ror.org/01qz5mb56"),
        vec!["doi:10.1234/first", "https://ror.org/01qz5mb56"]
    );
}
#[test]
fn test_offline_gather_rejects_remote_input() {
    let output = run(
        "https://example.com/document.txt",
        &TuiOptions {
            offline: true,
            ..disabled_database()
        },
    );
    assert_eq!(output.checks.len(), 1);
    assert!(output.discoveries.is_empty());
}
#[test]
fn test_offline_remote_search_reports_error_without_spawning() {
    let mut app = App::with_options(
        Screen::Gather,
        TuiOptions {
            offline: true,
            ..disabled_database()
        },
    );
    app.gather.mode = GatherMode::OstiProjects;
    app.gather.input = "ACORN".to_string();
    start_remote(&mut app, false);
    assert!(app.gather.remote_error.as_deref().is_some_and(|value| value.contains("offline")));
    assert!(app.gather_remote.is_none());
}
#[test]
fn test_prose_that_mentions_a_url_is_gathered_as_text() {
    let output = run("see https://example.com/page for details", &disabled_database());
    assert!(output.checks.is_empty());
    assert_eq!(output.input_count, 1);
}
#[test]
fn test_render_supports_compact_terminal() {
    let backend = TestBackend::new(60, 16);
    let mut terminal = Terminal::new(backend).expect("test backend should initialize");
    let mut app = App::with_options(Screen::Gather, disabled_database());
    assert!(terminal.draw(|frame| render(frame, &mut app)).is_ok());
}
#[test]
fn test_selection_wraps_in_both_directions() {
    assert_eq!(next_index(2, 3), 0);
    assert_eq!(previous_index(0, 3), 2);
}
#[test]
fn test_tab_cycles_remote_gather_modes() {
    let mut app = App::with_options(Screen::Gather, disabled_database());
    handle_event(&mut app, press(KeyCode::Tab, KeyModifiers::NONE));
    assert_eq!(app.gather.mode, GatherMode::OstiProjects);
    assert_eq!(next_mode(GatherMode::OstiProjects), GatherMode::OstiPeople);
    assert_eq!(next_mode(GatherMode::OstiOrganizations), GatherMode::Local);
}
fn block_on<T>(future: impl core::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(future)
}
fn database(name: &str) -> (PathBuf, TuiOptions) {
    let path = standard_project_folder(name, Some(temp_dir())).with_extension("db");
    let options = TuiOptions {
        database_path: Some(path.clone()),
        ..TuiOptions::default()
    };
    (path, options)
}
fn disabled_database() -> TuiOptions {
    TuiOptions {
        no_local_database: true,
        ..TuiOptions::default()
    }
}
fn press(code: KeyCode, modifiers: KeyModifiers) -> Event {
    Event::Key(KeyEvent::new(code, modifiers))
}
fn run(input: &str, options: &TuiOptions) -> GatherOutput {
    block_on(gather(input, options, &AtomicBool::new(false)))
}
