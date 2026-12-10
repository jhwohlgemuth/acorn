use super::*;
use serde_json::{json, to_value};

fn headless_line(event: &ChatEvent) -> String {
    match event {
        | ChatEvent::Attached(target) => format!("attached {} as {}", target.source, target.standard),
        | ChatEvent::Turn(turn) => format!("{event}: {}", turn.text),
        | ChatEvent::Failed(message) => format!("{event}: {message}"),
        | ChatEvent::Cancelled | ChatEvent::Cleared => event.to_string(),
    }
}
#[test]
fn test_actions_and_events_have_stable_json_snapshots() {
    let target = AttachedTarget {
        source: Location::from("activity.json"),
        standard: Standard::ResearchActivityData,
    };
    let target_json = to_value(&target).expect("target JSON");
    let actions = [
        ChatAction::Attach(target.clone()),
        ChatAction::AssistantText("answer".into()),
        ChatAction::Cancel,
        ChatAction::Clear,
        ChatAction::Failure("timeout".into()),
        ChatAction::ToolResult("check: 1 issue".into()),
        ChatAction::UserText("question".into()),
    ];
    let events = actions
        .iter()
        .map(|action| ChatState::default().dispatch(action.clone()).event)
        .collect::<Vec<_>>();
    assert_eq!(
        to_value(&actions).expect("action JSON"),
        json!([
            {"Attach": target_json},
            {"AssistantText": "answer"},
            "Cancel",
            "Clear",
            {"Failure": "timeout"},
            {"ToolResult": "check: 1 issue"},
            {"UserText": "question"},
        ])
    );
    assert_eq!(
        to_value(&events).expect("event JSON"),
        json!([
            {"Attached": target_json},
            {"Turn": {"role": "Assistant", "text": "answer"}},
            "Cancelled",
            "Cleared",
            {"Failed": "timeout"},
            {"Turn": {"role": "Tool", "text": "check: 1 issue"}},
            {"Turn": {"role": "User", "text": "question"}},
        ])
    );
    let decoded: Vec<ChatAction> = serde_json::from_value(to_value(&actions).expect("action JSON")).expect("decoded actions");
    assert_eq!(decoded, actions);
}
#[test]
fn test_attachment_and_clear_are_explicit_events() {
    let target = AttachedTarget {
        source: Location::from("activity.json"),
        standard: Standard::ResearchActivityData,
    };
    let first = ChatState::default().dispatch(ChatAction::Attach(target.clone()));
    assert_eq!(first.event, ChatEvent::Attached(target.clone()));
    assert_eq!(first.state.target(), Some(&target));
    let cleared = first.state.dispatch(ChatAction::Clear);
    assert_eq!(cleared.event, ChatEvent::Cleared);
    assert!(cleared.state.events().is_empty());
    assert!(cleared.state.target().is_none());
    assert_eq!(first.state.events().len(), 1);
}
#[test]
fn test_cancellation_does_not_add_a_turn() {
    let state = ChatState::default().dispatch(ChatAction::Cancel).state;
    assert_eq!(state.events(), &[ChatEvent::Cancelled]);
    assert!(state.context().turns.is_empty());
}
#[test]
fn test_context_keeps_complete_utf8_turns_under_byte_limit() {
    let first = ChatState::default().dispatch(ChatAction::UserText("é".repeat(16_384))).state;
    let state = first.dispatch(ChatAction::AssistantText("next".into())).state;
    let context = state.context();
    assert_eq!(state.events().len(), 2);
    assert_eq!(context.turns.len(), 1);
    assert_eq!(context.turns.first().map(|turn| turn.text.as_str()), Some("next"));
    assert!(context.omitted);
}
#[test]
fn test_context_trims_to_sixteen_turns_without_losing_history() {
    let state = (0..18).fold(ChatState::default(), |state, index| {
        state.dispatch(ChatAction::UserText(index.to_string())).state
    });
    let context = state.context();
    assert_eq!(state.events().len(), 18);
    assert_eq!(context.turns.len(), 16);
    assert_eq!(context.turns.first().map(|turn| turn.text.as_str()), Some("2"));
    assert_eq!(context.turns.last().map(|turn| turn.text.as_str()), Some("17"));
    assert!(context.omitted);
}
#[test]
fn test_event_order_and_failure_retention() {
    let state = [
        ChatAction::UserText("question".into()),
        ChatAction::Failure("timeout".into()),
        ChatAction::ToolResult("check: 1 issue".into()),
    ]
    .into_iter()
    .fold(ChatState::default(), |state, action| state.dispatch(action).state);
    assert_eq!(state.events().len(), 3);
    assert_eq!(
        state.context().turns.iter().map(|turn| turn.role).collect::<Vec<_>>(),
        vec![ChatRole::User, ChatRole::Tool]
    );
    assert!(matches!(state.events().get(1), Some(ChatEvent::Failed(message)) if message == "timeout"));
}
#[test]
fn test_headless_consumer_drives_a_conversation_without_a_terminal() {
    let target = AttachedTarget {
        source: Location::from("activity.json"),
        standard: Standard::ResearchActivityData,
    };
    let actions = [
        ChatAction::Attach(target.clone()),
        ChatAction::ToolResult("check: 1 issue in activity.json".into()),
        ChatAction::UserText("Explain the issue".into()),
        ChatAction::AssistantText("The title is missing".into()),
        ChatAction::ToolResult("Fix title declined".into()),
        ChatAction::Cancel,
    ];
    let (state, lines) = actions.into_iter().fold((ChatState::default(), Vec::new()), |(state, lines), action| {
        let transition = state.dispatch(action);
        let lines = lines.into_iter().chain([headless_line(&transition.event)]).collect::<Vec<_>>();
        (transition.state, lines)
    });
    let expected_attached = format!("attached activity.json as {}", Standard::ResearchActivityData);
    assert_eq!(
        lines,
        vec![
            expected_attached.as_str(),
            "tool: check: 1 issue in activity.json",
            "user: Explain the issue",
            "assistant: The title is missing",
            "tool: Fix title declined",
            "cancelled",
        ]
    );
    assert_eq!(state.target(), Some(&target));
    assert_eq!(state.context().turns.len(), 4);
    assert!(!state.context().omitted);
    let cleared = state.dispatch(ChatAction::Clear);
    assert_eq!(headless_line(&cleared.event), "cleared");
    assert!(cleared.state.events().is_empty() && cleared.state.target().is_none());
    assert_eq!(state.events().len(), 6);
}
