use crate::{
    app::{App, GatherDiscovery, GatherMode, GatherState},
    Screen, TuiOptions,
};
use acorn::{
    analyzer::host::discovery::{Record, Records, RemoteProvider, RemoteSearchRequest},
    io::{document::SourceDocument, files_all},
};
use acorn_analysis::{check_err, Check, CheckCategory};
use acorn_host::fs::file_uri_to_path;
use acorn_schema::{
    discovery::{RemoteEntity, RemoteOrganizationRole},
    pid::{Identifier, PID},
    vocabulary::VocabularyFuzzyMode,
};
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use futures::future::join_all;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Frame,
};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, TryRecvError},
        Arc,
    },
    thread,
};

/// Results of one local gather.
#[derive(Clone, Debug)]
pub(crate) struct GatherOutput {
    checks: Vec<Check>,
    discoveries: Vec<GatherDiscovery>,
    input_count: usize,
}
/// Handle to a local gather on a worker thread; dropping it cancels the gather.
pub(crate) struct LocalGather {
    cancelled: Arc<AtomicBool>,
    receiver: Receiver<GatherOutput>,
}
impl Drop for LocalGather {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }
}
impl TryFrom<&Record> for GatherDiscovery {
    type Error = ();
    /// Fails for checks and findings, which name no identifier.
    fn try_from(record: &Record) -> core::result::Result<Self, Self::Error> {
        if let Record::Discovery {
            identifier,
            identifier_type,
            source,
            source_format,
            ..
        } = record
        {
            Ok(Self {
                identifier: identifier.clone(),
                identifier_type: identifier_type.as_ref().to_string(),
                source: source.clone(),
                source_format: source_format.clone(),
            })
        } else {
            Err(())
        }
    }
}
impl GatherOutput {
    fn failed(message: &str) -> Self {
        Self {
            checks: vec![failure(message, "<gather>")],
            discoveries: Vec::new(),
            input_count: 0,
        }
    }
}
impl LocalGather {
    /// Load and persist inputs without blocking the event loop.
    fn start(input: String, options: TuiOptions) -> Self {
        let cancelled = Arc::new(AtomicBool::new(false));
        let (sender, receiver) = mpsc::channel();
        let flag = Arc::clone(&cancelled);
        thread::spawn(move || {
            let output = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map(|runtime| runtime.block_on(gather(&input, &options, &flag)))
                .unwrap_or_else(|why| GatherOutput::failed(&why.to_string()));
            let _ = sender.send(output);
        });
        Self { cancelled, receiver }
    }
}
fn failure(message: &str, source: &str) -> Check {
    check_err!(CheckCategory::Schema, message: message.to_string(), uri: source.to_string())
}
/// Load, discover, and persist through the services that `acorn gather` uses.
///
/// Nothing is persisted once `cancelled` is set.
async fn gather(input: &str, options: &TuiOptions, cancelled: &AtomicBool) -> GatherOutput {
    let loaded = load_input(input.trim(), options.offline).await;
    let input_count = loaded.len();
    let checks = loaded
        .iter()
        .filter_map(|value| value.as_ref().err().map(|check| check.as_ref().clone()))
        .collect::<Vec<_>>();
    let sources = loaded.into_iter().filter_map(core::result::Result::ok).collect::<Vec<_>>();
    let records = Records::from(sources);
    let discoveries = records.iter().filter_map(|record| record.try_into().ok()).collect();
    let skipped = options.no_local_database || cancelled.load(Ordering::SeqCst);
    let persistence_checks = if skipped {
        Vec::new()
    } else {
        let (_, checks) = records.admit(VocabularyFuzzyMode::default(), &options.database_path);
        checks.into_iter().filter(Check::is_failure).collect()
    };
    GatherOutput {
        checks: checks.into_iter().chain(persistence_checks).collect(),
        discoveries,
        input_count,
    }
}
pub fn handle_event(app: &mut App, event: Event) {
    match event {
        | Event::Key(key) if key.kind == KeyEventKind::Press || key.kind == KeyEventKind::Repeat => match key.code {
            | KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => app.should_quit = true,
            | KeyCode::Char('l') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                let mode = app.gather.mode;
                app.gather = GatherState::new();
                app.gather.mode = mode;
                app.gather_local = None;
            }
            | KeyCode::Char('o') if key.modifiers.contains(KeyModifiers::CONTROL) && app.gather.mode != GatherMode::Local => {
                app.gather.organization_filter = !app.gather.organization_filter;
            }
            | KeyCode::Char('r') if key.modifiers.contains(KeyModifiers::CONTROL) && app.gather.mode != GatherMode::Local => {
                app.gather.organization_role = next_role(app.gather.organization_role);
            }
            | KeyCode::Char('a') if key.modifiers.contains(KeyModifiers::CONTROL) && app.gather.mode != GatherMode::Local => start_remote(app, true),
            | KeyCode::Char(character) => app.gather.input.push(character),
            | KeyCode::Backspace => {
                app.gather.input.pop();
            }
            | KeyCode::Down => {
                let length = match app.gather.mode {
                    | GatherMode::Local => app.gather.discoveries.len(),
                    | _ => app.gather.remote_matches.len(),
                };
                app.gather.selected_index = next_index(app.gather.selected_index, length);
            }
            | KeyCode::Enter => match app.gather.mode {
                | GatherMode::Local if app.gather_local.is_none() => {
                    app.gather_local = Some(LocalGather::start(app.gather.input.clone(), app.options.clone()));
                }
                | GatherMode::Local => {}
                | _ => start_remote(app, false),
            },
            | KeyCode::PageDown if app.gather.mode != GatherMode::Local && app.gather.remote_has_more => {
                app.gather.remote_offset = app.gather.remote_offset.saturating_add(20);
                start_remote(app, false);
            }
            | KeyCode::PageUp if app.gather.mode != GatherMode::Local => {
                app.gather.remote_offset = app.gather.remote_offset.saturating_sub(20);
                start_remote(app, false);
            }
            | KeyCode::Esc => app.navigate_to(Screen::Dashboard),
            | KeyCode::Tab => {
                app.gather.mode = next_mode(app.gather.mode);
                app.gather.selected_index = 0;
                app.gather.remote_matches.clear();
                app.gather.remote_error = None;
            }
            | KeyCode::Up => {
                let length = match app.gather.mode {
                    | GatherMode::Local => app.gather.discoveries.len(),
                    | _ => app.gather.remote_matches.len(),
                };
                app.gather.selected_index = previous_index(app.gather.selected_index, length);
            }
            | _ => {}
        },
        | _ => {}
    }
}
fn input_values(input: &str) -> Vec<String> {
    let parsed = shell_words::split(input).unwrap_or_default();
    match parsed.len() > 1 && parsed.iter().all(|value| is_explicit_input(value)) {
        | true => parsed,
        | false => vec![input.to_string()],
    }
}
fn is_explicit_input(input: &str) -> bool {
    file_uri_to_path(input).is_ok_and(|path| path.exists())
        || input.starts_with("http://")
        || input.starts_with("https://")
        || !Identifier::find_all(input).is_empty()
}
async fn load_input(input: &str, offline: bool) -> Vec<core::result::Result<SourceDocument, Box<Check>>> {
    join_all(input_values(input).iter().map(|value| load_value(value, offline)))
        .await
        .into_iter()
        .flatten()
        .collect()
}
async fn load_value(input: &str, offline: bool) -> Vec<core::result::Result<SourceDocument, Box<Check>>> {
    let path = file_uri_to_path(input).unwrap_or_else(|_| PathBuf::from(input));
    let explain = |why: String, source: &str| Box::new(failure(&why, source));
    let persistent = Identifier::find_all(input).into_iter().any(|identifier| identifier.kind != PID::URL);
    let remote = input.starts_with("http://") || input.starts_with("https://");
    match (input.is_empty(), path.exists(), persistent || remote) {
        | (true, _, _) => vec![Err(explain("Input cannot be empty".to_string(), "<input>"))],
        | (false, true, _) => files_all(path, None::<Vec<String>>)
            .into_iter()
            .filter(|path| path.is_file())
            .map(|path| SourceDocument::from_path(path.clone()).map_err(|why| explain(why.to_string(), &path.display().to_string())))
            .collect(),
        | (false, false, true) => vec![SourceDocument::load(input, offline).await.map_err(|why| explain(why.to_string(), input))],
        | (false, false, false) => vec![Ok(SourceDocument::init().content(input).format("text").source("<text>").build())],
    }
}
fn next_index(index: usize, length: usize) -> usize {
    match length {
        | 0 => 0,
        | _ => index.saturating_add(1) % length,
    }
}
fn next_mode(mode: GatherMode) -> GatherMode {
    match mode {
        | GatherMode::Local => GatherMode::OstiProjects,
        | GatherMode::OstiProjects => GatherMode::OstiPeople,
        | GatherMode::OstiPeople => GatherMode::OstiOrganizations,
        | GatherMode::OstiOrganizations => GatherMode::Local,
    }
}
fn next_role(role: RemoteOrganizationRole) -> RemoteOrganizationRole {
    match role {
        | RemoteOrganizationRole::Any => RemoteOrganizationRole::SiteOwner,
        | RemoteOrganizationRole::SiteOwner => RemoteOrganizationRole::Research,
        | RemoteOrganizationRole::Research => RemoteOrganizationRole::Sponsor,
        | RemoteOrganizationRole::Sponsor => RemoteOrganizationRole::Contributor,
        | RemoteOrganizationRole::Contributor => RemoteOrganizationRole::Developer,
        | RemoteOrganizationRole::Developer => RemoteOrganizationRole::Any,
    }
}
/// Collect finished background work without waiting for it.
pub(crate) fn poll(app: &mut App) {
    poll_local(app);
    poll_remote(app);
}
fn poll_local(app: &mut App) {
    let output = match app.gather_local.as_ref().map(|pending| pending.receiver.try_recv()) {
        | Some(Ok(output)) => Some(output),
        | Some(Err(TryRecvError::Disconnected)) => Some(GatherOutput::failed("Gather stopped before it finished")),
        | Some(Err(TryRecvError::Empty)) | None => None,
    };
    if let Some(output) = output {
        app.gather_local = None;
        app.gather.checks = output.checks;
        app.gather.discoveries = output.discoveries;
        app.gather.input_count = output.input_count;
        app.gather.selected_index = 0;
    }
}
fn poll_remote(app: &mut App) {
    let result = app.gather_remote.as_ref().and_then(|receiver| receiver.try_recv().ok());
    if let Some(result) = result {
        app.gather.remote_loading = false;
        app.gather_remote = None;
        match result {
            | Ok(response) => {
                app.gather.remote_total = response.total;
                app.gather.remote_offset = response.offset;
                app.gather.remote_has_more = response.has_more;
                app.gather.remote_matches = response.matches;
                app.gather.selected_index = 0;
            }
            | Err(why) => {
                app.gather.remote_matches.clear();
                app.gather.remote_error = Some(why);
            }
        }
    }
}
fn previous_index(index: usize, length: usize) -> usize {
    match (index, length) {
        | (_, 0) => 0,
        | (0, _) => length.saturating_sub(1),
        | _ => index.saturating_sub(1),
    }
}
pub fn render(frame: &mut Frame, app: &mut App) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(4),
            Constraint::Length(3),
        ])
        .split(frame.area());
    render_title(frame, rows[0], app);
    render_input(frame, rows[1], app);
    render_summary(frame, rows[2], app);
    render_output(frame, rows[3], app);
    render_controls(frame, rows[4], app);
}
fn render_controls(frame: &mut Frame, area: Rect, app: &App) {
    let controls = match app.gather.mode {
        | GatherMode::Local => " [Tab] Mode · [Enter] Gather · [↑↓] Select · [Ctrl+L] Clear · [Esc] Back ",
        | _ => " [Tab] Mode · [Enter] Search · [PgUp/PgDn] Page · [Ctrl+A] All · [Ctrl+O] Org · [Ctrl+R] Role · [Esc] Back ",
    };
    frame.render_widget(
        Paragraph::new(controls)
            .block(Block::default().borders(Borders::TOP).border_style(Style::default().fg(app.theme.border)))
            .alignment(Alignment::Center)
            .style(Style::default().fg(app.theme.text_muted)),
        area,
    );
}
fn render_input(frame: &mut Frame, area: Rect, app: &App) {
    let value = match app.gather.input.is_empty() {
        | true if app.gather.mode == GatherMode::Local => {
            Span::styled("Path, directory, URL, PID, or text", Style::default().fg(app.theme.text_muted))
        }
        | true => Span::styled("Search term, DOI, ORCID, or organization", Style::default().fg(app.theme.text_muted)),
        | false => Span::styled(app.gather.input.as_str(), Style::default().fg(app.theme.text)),
    };
    frame.render_widget(
        Paragraph::new(Line::from(value)).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Input ")
                .border_style(Style::default().fg(app.theme.border)),
        ),
        area,
    );
    let offset = app.gather.input.chars().count().min(usize::from(area.width.saturating_sub(4))) as u16;
    frame.set_cursor_position((area.x.saturating_add(2).saturating_add(offset), area.y.saturating_add(1)));
}
fn render_output(frame: &mut Frame, area: Rect, app: &App) {
    if app.gather.mode != GatherMode::Local {
        render_remote_output(frame, area, app);
        return;
    }
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(area);
    let discoveries = match app.gather.discoveries.is_empty() {
        | true => vec![ListItem::new(Span::styled(
            " No identifiers gathered",
            Style::default().fg(app.theme.text_muted),
        ))],
        | false => app
            .gather
            .discoveries
            .iter()
            .map(|discovery| {
                ListItem::new(vec![
                    Line::from(vec![
                        Span::styled(format!(" {:<8}", discovery.identifier_type), Style::default().fg(app.theme.accent)),
                        Span::styled(discovery.identifier.clone(), Style::default().fg(app.theme.text)),
                    ]),
                    Line::from(Span::styled(
                        format!("          {} ({})", discovery.source, discovery.source_format),
                        Style::default().fg(app.theme.text_muted),
                    )),
                ])
            })
            .collect(),
    };
    let selection = (!app.gather.discoveries.is_empty()).then_some(app.gather.selected_index.min(app.gather.discoveries.len().saturating_sub(1)));
    let mut state = ListState::default().with_selected(selection);
    frame.render_stateful_widget(
        List::new(discoveries)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Discoveries ")
                    .border_style(Style::default().fg(app.theme.border)),
            )
            .highlight_style(Style::default().bg(app.theme.selection_bg).fg(app.theme.selection_fg))
            .highlight_symbol("› "),
        columns[0],
        &mut state,
    );
    let checks = match app.gather.checks.is_empty() {
        | true => vec![Line::from(Span::styled(" No failures", Style::default().fg(app.theme.success)))],
        | false => app
            .gather
            .checks
            .iter()
            .map(|check| {
                Line::from(vec![
                    Span::styled(format!(" {} ", check.severity), Style::default().fg(app.theme.error)),
                    Span::styled(check.message.clone(), Style::default().fg(app.theme.text)),
                ])
            })
            .collect(),
    };
    frame.render_widget(
        Paragraph::new(checks).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Checks ")
                .border_style(Style::default().fg(app.theme.border)),
        ),
        columns[1],
    );
}
fn render_remote_output(frame: &mut Frame, area: Rect, app: &App) {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
        .split(area);
    let items = match (&app.gather.remote_error, app.gather.remote_matches.is_empty()) {
        | (Some(why), _) => vec![ListItem::new(Span::styled(why.clone(), Style::default().fg(app.theme.error)))],
        | (None, true) => vec![ListItem::new(Span::styled(" No matches", Style::default().fg(app.theme.text_muted)))],
        | (None, false) => app
            .gather
            .remote_matches
            .iter()
            .map(|value| {
                ListItem::new(vec![
                    Line::from(Span::styled(format!(" {}", value.title), Style::default().fg(app.theme.text))),
                    Line::from(Span::styled(
                        format!("   {}", value.identifier),
                        Style::default().fg(app.theme.text_muted),
                    )),
                ])
            })
            .collect(),
    };
    let selection =
        (!app.gather.remote_matches.is_empty()).then_some(app.gather.selected_index.min(app.gather.remote_matches.len().saturating_sub(1)));
    let mut state = ListState::default().with_selected(selection);
    frame.render_stateful_widget(
        List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" OSTI matches ")
                    .border_style(Style::default().fg(app.theme.border)),
            )
            .highlight_style(Style::default().bg(app.theme.selection_bg).fg(app.theme.selection_fg))
            .highlight_symbol("› "),
        columns[0],
        &mut state,
    );
    let detail = app
        .gather
        .remote_matches
        .get(app.gather.selected_index)
        .and_then(|value| serde_json::to_string_pretty(&value.metadata).ok())
        .unwrap_or_else(|| "Select a result to inspect its metadata".to_string());
    frame.render_widget(
        Paragraph::new(detail).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Details ")
                .border_style(Style::default().fg(app.theme.border)),
        ),
        columns[1],
    );
}
fn render_summary(frame: &mut Frame, area: Rect, app: &App) {
    let failures = app.gather.checks.iter().filter(|check| check.is_failure()).count();
    let persistence = if app.options.no_local_database { "disabled" } else { "enabled" };
    let summary = match app.gather.mode {
        | GatherMode::Local if app.gather_local.is_some() => " Gathering… ".to_string(),
        | GatherMode::Local => format!(
            " Inputs: {}  ·  Discoveries: {}  ·  Failures: {}  ·  Database: {} ",
            app.gather.input_count,
            app.gather.discoveries.len(),
            failures,
            persistence,
        ),
        | _ if app.gather.remote_loading => " Loading OSTI results… ".to_string(),
        | _ => format!(
            " Matches: {}  ·  Project total: {}  ·  Offset: {}  ·  More: {} ",
            app.gather.remote_matches.len(),
            app.gather.remote_total,
            app.gather.remote_offset,
            app.gather.remote_has_more,
        ),
    };
    frame.render_widget(
        Paragraph::new(summary)
            .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(app.theme.border)))
            .alignment(Alignment::Center),
        area,
    );
}
fn render_title(frame: &mut Frame, area: Rect, app: &App) {
    let mode = if app.options.offline { "offline" } else { "online" };
    let source = match app.gather.mode {
        | GatherMode::Local => "local",
        | GatherMode::OstiProjects => "OSTI projects",
        | GatherMode::OstiPeople => "OSTI people",
        | GatherMode::OstiOrganizations => "OSTI organizations",
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" ACORN Gather ", Style::default().fg(app.theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled(format!("· {source} · {mode}"), Style::default().fg(app.theme.text_muted)),
        ]))
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(app.theme.accent)))
        .alignment(Alignment::Center),
        area,
    );
}
fn start_remote(app: &mut App, all: bool) {
    if app.options.offline {
        app.gather.remote_error = Some("OSTI search is unavailable in offline mode".to_string());
    } else if !app.gather.remote_loading {
        let entity = match app.gather.mode {
            | GatherMode::OstiProjects => RemoteEntity::Project,
            | GatherMode::OstiPeople => RemoteEntity::Person,
            | GatherMode::OstiOrganizations => RemoteEntity::Organization,
            | GatherMode::Local => return,
        };
        let input = app.gather.input.trim().to_string();
        let organization_filter = app.gather.organization_filter || entity == RemoteEntity::Organization;
        let request = RemoteSearchRequest::init()
            .provider(RemoteProvider::Osti)
            .entity(entity)
            .queries((!organization_filter && !input.is_empty()).then_some(input.clone()).into_iter().collect())
            .maybe_organization(organization_filter.then_some(input))
            .organization_role(app.gather.organization_role)
            .limit(20)
            .offset(app.gather.remote_offset)
            .all(all)
            .build();
        let (sender, receiver) = mpsc::channel();
        app.gather_remote = Some(receiver);
        app.gather.remote_loading = true;
        app.gather.remote_error = None;
        thread::spawn(move || {
            let result = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|why| why.to_string())
                .and_then(|runtime| {
                    runtime
                        .block_on(request.search())
                        .map_err(|why| why.to_string())
                        .and_then(|responses| responses.into_iter().next().ok_or_else(|| "OSTI returned no response".to_string()))
                });
            let _ = sender.send(result);
        });
    }
}

#[cfg(test)]
mod tests;
