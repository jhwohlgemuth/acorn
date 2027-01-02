use super::connection::{sharing, Readiness, Route};
use super::dock::{Alertness, DockEdge, Mood, Reaction, Signs};
use super::exchange::{Entry, Evidence, Exchange};
use super::fixes::AcceptedFix;
use super::notice::{Occasion, Outcome};
use super::window::{Mirror, Order, Update};
use super::{connections, initially_hidden, uses_service, AvatarStyle, OakleyView};
use crate::assistant::display::ReplyView;
use crate::assistant::{Consent, Service};
use acorn_core::Untrusted;
use acorn_web::session::SuppliedFile;
use acorn_web::util::constants::oakley::{CHECK_QUESTION, NO_MISTAKES};
use alloc::collections::BTreeSet;
use serde_json::{json, Value};
use strum::IntoEnumIterator;

#[test]
fn test_avatar_follows_the_theme_unless_a_known_style_is_saved() {
    assert_eq!(AvatarStyle::saved(None), AvatarStyle::Theme);
    assert_eq!(AvatarStyle::saved(Some("pixelated")), AvatarStyle::Theme);
    let restored = AvatarStyle::iter()
        .map(|style| AvatarStyle::saved(Some(style.as_ref())))
        .collect::<Vec<_>>();
    assert_eq!(restored, AvatarStyle::iter().collect::<Vec<_>>());
}
#[test]
fn test_check_is_asked_as_a_question_of_the_person() {
    let answer = Entry::Oakley {
        is_cut: false,
        provenance: None,
        view: ReplyView::from_agent(Untrusted::new("Two.")),
    };
    let entries = [Entry::User("How many?".into()), answer, Entry::Check];
    let asked = Entry::turns(&entries).last().cloned();
    assert_eq!(asked, Some(json!({"role": "user", "text": CHECK_QUESTION})));
    assert!(CHECK_QUESTION.ends_with(&format!("reply only with: {NO_MISTAKES}")));
}
#[test]
fn test_check_needs_a_statement_of_the_answer_or_the_fixed_sentence() {
    let is_checked = |answer: &str, reply: &str| {
        let said = Entry::Oakley {
            is_cut: false,
            provenance: None,
            view: ReplyView::from_agent(Untrusted::new(answer)),
        };
        Entry::is_checked_by(&[said, Entry::Check], &Untrusted::new(reply))
    };
    let answer = "The pump runs at **60 degrees**, so it doesn\u{2019}t need the larger fan.";
    let checks = [
        "I found no mistakes.",
        "**I found no mistakes**",
        "\"The pump runs at 60 degrees\" is wrong: the notes say 40.",
        "- \u{201C}60 degrees\u{201D}: the notes say 40.",
        "| Statement | Shown by |\n| --- | --- |\n| 60 degrees | 40 degrees |",
        "The notes do not say that it doesn't need the larger fan.",
    ];
    checks.into_iter().for_each(|reply| assert!(is_checked(answer, reply), "{reply}"));
    let others = [
        "Checking my last answer...",
        "Comparing the answer with the steps and the context",
        "I found the following mistakes:",
        "Reviewing \"the last answer\"",
        "...",
    ];
    others.into_iter().for_each(|reply| assert!(!is_checked(answer, reply), "{reply}"));
    assert!(is_checked("Two.", "\"Two\" is wrong. The record lists three."));
    assert!(!is_checked("Two.", "Checking my last answer..."));
}
#[test]
fn test_check_results_are_dropped_when_they_are_no_longer_shared() {
    let file = |path: &str| SuppliedFile {
        path: path.into(),
        content: "{}".into(),
    };
    let files = [file("a.json"), file("b.json")];
    let kept = Evidence::of(Exchange::default(), Some("local".into()), &files).unwrap();
    assert!(kept.is_current("local", &files));
    assert!(kept.is_current("local", &[file("a.json"), file("b.json"), file("c.json")]));
    assert!(!kept.is_current("local", &files[..1]), "A removed file is not sent again");
    assert!(!kept.is_current("other", &files), "Another connection or choice gets nothing");
}
#[test]
fn test_check_results_are_kept_only_for_a_shared_answer() {
    let allowed = || Some("local".to_owned());
    let mut exchange = Exchange::default();
    assert!(Evidence::of(exchange.clone(), allowed(), &[]).is_some());
    assert!(Evidence::of(exchange.clone(), None, &[]).is_none());
    exchange.is_check = true;
    assert!(Evidence::of(exchange, allowed(), &[]).is_none());
}
#[test]
fn test_connection_overview_names_the_first_thing_that_is_missing() {
    let endpoint = |model: &str| Route::Endpoint {
        model: model.to_owned(),
        origin: "http://localhost:11434".to_owned(),
    };
    let agent = Route::Agent("Codex".to_owned());
    assert_eq!(Route::Service(None).readiness(true, false), Readiness::Disconnected);
    assert_eq!(endpoint(" ").readiness(false, false), Readiness::ModelMissing);
    assert_eq!(endpoint("llama3.1:8b").readiness(true, true), Readiness::Ready);
    assert_eq!(agent.readiness(true, true), Readiness::Offline);
    assert_eq!(agent.readiness(false, false), Readiness::Unconfirmed);
    assert_eq!(agent.readiness(true, false), Readiness::Ready);
    assert_eq!(Route::Needle.readiness(true, true), Readiness::Ready);
}
#[test]
fn test_connection_overview_says_what_answers_and_what_it_can_get() {
    let service = Service {
        data_handling: String::new(),
        model: "llama3.1:8b".to_owned(),
        origin: "http://127.0.0.1:8787".to_owned(),
        provider: "openai-compatible".to_owned(),
        session: "a secret that never shows".to_owned(),
    };
    let endpoint = Route::Endpoint {
        model: String::new(),
        origin: "https://models.example.org".to_owned(),
    };
    assert_eq!(
        Route::Service(Some(service)).describe(),
        "llama3.1:8b · OpenAI-compatible · 127.0.0.1:8787"
    );
    assert_eq!(Route::Service(None).describe(), "needs an assistant service");
    assert_eq!(endpoint.describe(), "models.example.org");
    assert_eq!(Route::Agent("Claude".to_owned()).describe(), "Claude · agent on this computer");
    assert_eq!(sharing(false, 3), "Gets only your messages");
    assert_eq!(
        [0, 1, 70].map(|files| sharing(true, files)),
        ["No loaded files to share", "Can share 1 loaded file", "Can share 70 loaded files"]
    );
}
#[test]
fn test_desktop_adds_the_service_to_its_own_connections() {
    let values = |native| connections(native).into_iter().map(|(value, _, _)| value).collect::<Vec<_>>();
    assert_eq!(values(true), ["acp", "endpoint", "needle", "service"]);
    assert_eq!(values(false), ["browser", "acp", "endpoint", "needle"]);
    assert_eq!(
        values(true).into_iter().filter(|value| uses_service(true, value)).collect::<Vec<_>>(),
        ["service"]
    );
    assert!(values(false).into_iter().all(|value| uses_service(false, value)));
}
#[test]
fn test_desktop_saved_hidden_choice_wins() {
    assert!(initially_hidden(Some(true), true));
}
#[test]
fn test_desktop_shows_oakley_by_default() {
    assert!(!initially_hidden(None, true));
}
#[test]
fn test_dock_is_on_the_right_unless_a_known_edge_is_saved() {
    assert_eq!(DockEdge::saved(None), DockEdge::Right);
    assert_eq!(DockEdge::saved(Some("left")), DockEdge::Right);
    let restored = DockEdge::iter().map(|edge| DockEdge::saved(Some(edge.as_ref()))).collect::<Vec<_>>();
    assert_eq!(restored, DockEdge::iter().collect::<Vec<_>>());
}
#[test]
fn test_fixes_follow_undo_and_redo() {
    let made = |fix: &str, before: &str, after: &str| AcceptedFix {
        after: after.into(),
        before: before.into(),
        fix: fix.into(),
        path: "a.json".into(),
        saved: "saved".into(),
    };
    let all = [made("0:a", "typed", "typed a"), made("1:b", "typed a", "typed a b")];
    let decided = |fixes: &[(&str, bool)]| fixes.iter().map(|(fix, accepted)| ((*fix).to_owned(), *accepted)).collect::<Vec<_>>();
    let both = decided(&[("0:a", true), ("1:b", true), ("2:c", false), ("3:d", true)]);
    let settled = |before: &[(String, bool)], text: &str| AcceptedFix::settled(&all, before, |path| (path == "a.json").then(|| text.to_owned()));
    assert_eq!(settled(&both, "typed a b"), both);
    let first = decided(&[("0:a", true), ("2:c", false), ("3:d", true)]);
    assert_eq!(settled(&both, "typed a"), first, "the second fix waits again");
    let neither = decided(&[("2:c", false), ("3:d", true)]);
    assert_eq!(settled(&first, "typed"), neither);
    assert_eq!(settled(&both, "saved"), neither, "all unsaved changes were discarded");
    assert_eq!(settled(&both, "typed a b and more"), both, "typing after a fix does not undo it");
    assert_eq!(AcceptedFix::settled(&all, &both, |_| None), both, "the file was removed");
    let redone = settled(&neither, "typed a b");
    assert_eq!(redone, decided(&[("2:c", false), ("3:d", true), ("0:a", true), ("1:b", true)]));
    assert_eq!(settled(&redone, "typed a b"), redone, "nothing is left to settle");
    let declined = decided(&[("1:b", false)]);
    assert_eq!(
        settled(&declined, "typed a"),
        decided(&[("1:b", false), ("0:a", true)]),
        "a fix can be declined after undo"
    );
}
#[test]
fn test_fixes_that_were_undone_are_forgotten_with_the_next_one() {
    let made = |fix: &str, path: &str, before: &str, after: &str| AcceptedFix {
        after: after.into(),
        before: before.into(),
        fix: fix.into(),
        path: path.into(),
        saved: "0".into(),
    };
    let mut all = Vec::new();
    made("a", "a.json", "0", "1").keep(&mut all);
    made("b", "a.json", "1", "2").keep(&mut all);
    made("c", "b.json", "0", "1").keep(&mut all);
    made("d", "a.json", "1", "3").keep(&mut all);
    assert_eq!(all.iter().map(|entry| entry.fix.as_str()).collect::<Vec<_>>(), ["a", "c", "d"]);
    made("e", "a.json", "3 and typed", "4").keep(&mut all);
    assert_eq!(all.iter().map(|entry| entry.fix.as_str()).collect::<Vec<_>>(), ["a", "c", "d", "e"]);
}
#[test]
fn test_history_names_actions_only_where_oakley_stopped() {
    let answer = |text: &str, is_cut: bool| Entry::Oakley {
        is_cut,
        provenance: None,
        view: ReplyView::from_agent(Untrusted::new(text)),
    };
    let step = |summary: &str, ok: bool| Entry::Step {
        card: None,
        ok,
        output: "file content".repeat(100),
        summary: summary.into(),
    };
    let user = |text: &str| Entry::User(text.into());
    let texts = |entries: &[Entry]| {
        let turns = Entry::turns(entries);
        let text = |turn: &Value| turn.get("text").and_then(Value::as_str).unwrap_or_default().to_owned();
        turns.iter().map(text).collect::<Vec<_>>()
    };
    let finished = [user("Look"), step("Read a.json", true), answer("Fine.", false), user("Thanks")];
    assert_eq!(texts(&finished), ["Look", "Fine.", "Thanks"]);
    let failed = texts(&[user("Create two"), step("Create a.json", true), step("Create b.json", false)]);
    assert_eq!(failed.len(), 2);
    let note = failed.last().cloned().unwrap_or_default();
    assert!(
        note.contains("do not run them again") && note.contains("- Create a.json: done\n"),
        "{note}"
    );
    assert!(note.contains("- Create b.json: failed. file content") && note.len() < 600, "{note}");
    let cut = texts(&[
        user("Create two"),
        step("Create a.json", true),
        answer("Ask me to go on.", true),
        user("Go on"),
    ]);
    assert_eq!(cut.len(), 3);
    assert!(
        cut.get(1)
            .is_some_and(|text| text.contains("Create a.json: done") && text.ends_with("Ask me to go on.")),
        "{cut:?}"
    );
}
#[test]
fn test_left_alone_oakley_is_as_often_bored_as_asleep() {
    let seen = [0.0, 0.25, 0.49, 0.5, 0.75, 0.99].map(Alertness::left_alone);
    let [asleep, bored] = [Alertness::Asleep, Alertness::Bored];
    assert_eq!(seen, [asleep, asleep, asleep, bored, bored, bored]);
}
#[test]
fn test_mood_shows_the_most_pressing_sign() {
    let calm = Signs {
        alertness: Alertness::Awake,
        ..Signs::default()
    };
    let all = Signs {
        alertness: Alertness::Asleep,
        asking: true,
        busy: true,
        failed: true,
        running: true,
        speaking: true,
        unread: true,
    };
    let cases = [
        (Signs::default(), Mood::Sleeping),
        (
            Signs {
                alertness: Alertness::Bored,
                ..calm
            },
            Mood::Bored,
        ),
        (calm, Mood::Idle),
        (Signs { speaking: true, ..calm }, Mood::Speaking),
        (
            Signs {
                speaking: true,
                unread: true,
                ..calm
            },
            Mood::News,
        ),
        (
            Signs {
                failed: true,
                unread: true,
                ..calm
            },
            Mood::Stuck,
        ),
        (
            Signs {
                busy: true,
                failed: true,
                ..calm
            },
            Mood::Thinking,
        ),
        (
            Signs {
                busy: true,
                running: true,
                ..calm
            },
            Mood::Working,
        ),
        (all, Mood::Asking),
    ];
    cases
        .into_iter()
        .for_each(|(signs, mood)| assert_eq!(Mood::from(signs), mood, "{signs:?}"));
}
#[test]
fn test_notification_texts_are_short_and_plain_as_desktop_requires() {
    let texts = Occasion::iter().map(Occasion::text).collect::<BTreeSet<_>>();
    assert_eq!(texts.len(), Occasion::iter().count());
    assert!(texts.iter().all(|text| text.len() <= 120 && !text.contains(['<', '>', '&', '\n'])));
}
#[test]
fn test_notifications_stay_off_with_a_reason_when_they_cannot_show() {
    let refused = |outcome: &str| serde_json::from_value::<Outcome>(outcome.into()).unwrap().refusal().is_some();
    assert!(refused("blocked") && refused("unsupported"));
    assert!(!refused("shown") && !refused("opened"));
}
#[test]
fn test_reaction_gives_way_to_what_the_person_has_to_see() {
    let moods = [
        Mood::Asking,
        Mood::Stuck,
        Mood::Working,
        Mood::Thinking,
        Mood::News,
        Mood::Speaking,
        Mood::Bored,
        Mood::Sleeping,
        Mood::Idle,
    ];
    for reaction in Reaction::iter() {
        let held_back = moods.into_iter().filter(|mood| reaction.during(*mood).is_none()).collect::<Vec<_>>();
        assert_eq!(held_back, [Mood::Asking, Mood::Stuck], "{reaction:?}");
    }
}
#[test]
fn test_reactions_have_their_own_short_drawings() {
    let drawings = Reaction::iter().map(Reaction::drawings).collect::<Vec<_>>();
    let distinct = drawings.iter().flat_map(|(smooth, pixel)| [smooth, pixel]).collect::<BTreeSet<_>>();
    assert_eq!(distinct.len(), 12);
    assert!(Reaction::iter().all(|reaction| (500..=2_000).contains(&reaction.duration())));
    let names = Reaction::iter().map(|reaction| reaction.as_ref().to_owned()).collect::<Vec<_>>();
    assert_eq!(names, ["double-blink", "hop", "nod", "stretch", "wiggle", "wink"]);
}
#[test]
fn test_web_chat_window_gets_everything_it_shows_and_no_token() {
    let service = Service {
        data_handling: "Kept for a day".to_owned(),
        model: "llama3.1:8b".to_owned(),
        origin: "http://127.0.0.1:8787".to_owned(),
        provider: "openai-compatible".to_owned(),
        session: "a secret that never leaves".to_owned(),
    };
    let reply = Entry::Oakley {
        is_cut: false,
        provenance: None,
        view: ReplyView::from_agent(Untrusted::new("Done")),
    };
    let shown = Mirror {
        can_check: true,
        decisions: vec![("1:title".to_owned(), true)],
        question: Some(("3:1".to_owned(), "Delete a.json?".to_owned())),
        service: Some(service.clone()),
        turns: vec![Entry::User("Hello".to_owned()), reply],
        ..Mirror::default()
    };
    let sent = serde_json::to_string(&Update::Shown(Box::new(shown.clone()))).unwrap();
    assert!(!sent.contains("secret") && !sent.contains("session"), "{sent}");
    let expected = Mirror {
        service: Some(Service {
            session: String::new(),
            ..service
        }),
        ..shown
    };
    assert_eq!(serde_json::from_str::<Update>(&sent).unwrap(), Update::Shown(Box::new(expected)));
}
#[test]
fn test_web_chat_window_messages_match_what_the_script_sends() {
    let order = |value: Value| serde_json::from_value::<Order>(value).unwrap();
    assert_eq!(order(json!({"type": "check"})), Order::Check);
    assert_eq!(order(json!({"type": "opened"})), Order::Opened);
    assert_eq!(order(json!({"type": "seen"})), Order::Seen);
    assert_eq!(order(json!({"type": "closed", "message": null})), Order::Closed { message: None });
    let half = Some("half a question".to_owned());
    assert_eq!(
        order(json!({"type": "closed", "message": "half a question"})),
        Order::Closed { message: half }
    );
    assert_eq!(serde_json::from_value::<Update>(json!({"type": "left"})).unwrap(), Update::Left);
    let answer = Order::Answer {
        is_allowed: true,
        question: "3:1".to_owned(),
    };
    let asked = Order::Allow {
        asked: "a service".to_owned(),
    };
    assert_eq!(serde_json::to_value(asked).unwrap(), json!({"type": "allow", "asked": "a service"}));
    let decided = json!({"type": "decide", "accepted": true, "fix": "0:fix-1"});
    assert_eq!(serde_json::to_value(order(decided.clone())).unwrap(), decided);
    let sent = json!({"type": "answer", "is_allowed": true, "question": "3:1"});
    assert_eq!(serde_json::to_value(answer).unwrap(), sent);
}
#[test]
fn test_web_consent_is_for_the_connection_and_sharing_it_was_given_for() {
    let view = |model: &str, shares: bool| OakleyView {
        confirmed: false,
        connection_count: 1,
        connection_index: 0,
        consent_key: format!("{model} {shares}"),
        current_consent: Some(Consent {
            origin: "http://127.0.0.1:8787".to_owned(),
            model: model.to_owned(),
            provider: "openai-compatible".to_owned(),
            shares,
        }),
        endpoint: None,
        is_service: true,
        shares,
    };
    let agent = |model: &str, shares: bool| OakleyView {
        is_service: false,
        ..view(model, shares)
    };
    assert_eq!(view("one", true).asked(), view("one", true).asked());
    assert_ne!(view("one", true).asked(), view("two", true).asked());
    assert_ne!(view("one", false).asked(), view("one", true).asked());
    assert_eq!(agent("one", true).asked(), "one true");
}
#[test]
fn test_web_hides_oakley_by_default() {
    assert!(initially_hidden(None, false));
}
#[test]
fn test_web_saved_shown_choice_wins() {
    assert!(!initially_hidden(Some(false), false));
}
