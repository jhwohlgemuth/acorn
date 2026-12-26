use super::*;

const ACCESS: &str = "test-access-bearer-0123456789abcdef-XYZ";
const SECOND: Duration = Duration::from_secs(1);
fn after(start: Instant, seconds: u64) -> Instant {
    start.checked_add(Duration::from_secs(seconds)).expect("time")
}
fn code<T>(result: Result<T, ErrorReply>) -> Option<(ErrorCode, Option<u64>)> {
    result.err().map(|reply| (reply.error, reply.retry_after))
}
fn sessions(limits: AssistantLimits) -> Sessions {
    Sessions::new(&SecretString::from(ACCESS), limits)
}

#[test]
fn test_access_is_checked_and_rate_limited() {
    let start = Instant::now();
    let mut sessions = sessions(AssistantLimits {
        access_rate: 2,
        ..AssistantLimits::default()
    });
    let refused = Some((ErrorCode::Unauthenticated, None));
    assert_eq!(code(sessions.authorize(None, start)), refused);
    assert_eq!(code(sessions.authorize(Some("x"), start)), refused);
    assert_eq!(code(sessions.authorize(Some(ACCESS), start)), None);
    assert_eq!(code(sessions.authorize(Some(ACCESS), after(start, 30))), None);
    assert_eq!(
        code(sessions.authorize(Some(ACCESS), after(start, 45))),
        Some((ErrorCode::RateLimited, Some(15)))
    );
    assert_eq!(code(sessions.authorize(Some(ACCESS), after(start, 60))), None);
    assert_eq!(
        code(sessions.authorize(Some(ACCESS), after(start, 60))),
        Some((ErrorCode::RateLimited, Some(30)))
    );
}
#[test]
fn test_begin_allows_one_request_at_a_time() {
    let start = Instant::now();
    let mut sessions = sessions(AssistantLimits::default());
    sessions.open("a", start).expect("session");
    let key = sessions.begin(Some("a"), start).expect("slot");
    assert_eq!(code(sessions.begin(Some("a"), start)), Some((ErrorCode::Busy, Some(BUSY_RETRY))));
    sessions.finish(&key, start);
    assert_eq!(code(sessions.begin(Some("a"), start)), None);
    assert_eq!(code(sessions.begin(Some(ACCESS), start)), Some((ErrorCode::Unauthenticated, None)));
    assert_eq!(code(sessions.begin(None, start)), Some((ErrorCode::Unauthenticated, None)));
}
#[test]
fn test_begin_limits_the_session_rate() {
    let start = Instant::now();
    let mut sessions = sessions(AssistantLimits {
        session_rate: 1,
        ..AssistantLimits::default()
    });
    sessions.open("a", start).expect("session");
    sessions.open("b", start).expect("session");
    let mut ask = |bearer: &str, now: Instant| {
        let slot = sessions.begin(Some(bearer), now);
        slot.iter().for_each(|key| sessions.finish(key, now));
        code(slot)
    };
    assert_eq!(ask("a", start), None);
    assert_eq!(ask("a", start), Some((ErrorCode::RateLimited, Some(60))));
    assert_eq!(ask("b", start), None);
    assert_eq!(ask("a", after(start, 60)), None);
}
#[test]
fn test_generated_bearers_are_distinct_base64url() {
    let first = generate_bearer().expect("bearer");
    let second = generate_bearer().expect("bearer");
    assert_ne!(first.expose_secret(), second.expose_secret());
    assert_eq!(first.expose_secret().len(), 43);
    assert!(first
        .expose_secret()
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_')));
}
#[test]
fn test_idle_sessions_expire_and_answering_renews_them() {
    let start = Instant::now();
    let limits = AssistantLimits {
        session_seconds: 60,
        ..AssistantLimits::default()
    };
    let refused = Some((ErrorCode::Unauthenticated, None));
    let mut idle = sessions(limits);
    idle.open("a", start).expect("session");
    assert_eq!(code(idle.begin(Some("a"), after(start, 60))), refused);
    let mut renewed = sessions(limits);
    renewed.open("a", start).expect("session");
    let key = renewed.begin(Some("a"), after(start, 59)).expect("slot");
    assert_eq!(
        code(renewed.begin(Some("a"), after(start, 200))),
        Some((ErrorCode::Busy, Some(BUSY_RETRY)))
    );
    renewed.finish(&key, after(start, 200));
    assert_eq!(code(renewed.begin(Some("a"), after(start, 259))), None);
}
#[test]
fn test_open_evicts_the_longest_idle_session_at_the_cap() {
    let start = Instant::now();
    let mut sessions = sessions(AssistantLimits {
        max_sessions: 2,
        ..AssistantLimits::default()
    });
    sessions.open("a", start).expect("session");
    sessions.open("b", after(start, 1)).expect("session");
    sessions.open("c", after(start, 2)).expect("session");
    let refused = Some((ErrorCode::Unauthenticated, None));
    assert_eq!(code(sessions.begin(Some("a"), after(start, 3))), refused);
    assert_eq!(code(sessions.begin(Some("b"), after(start, 3))), None);
    assert_eq!(code(sessions.begin(Some("c"), after(start, 3))), None);
    assert_eq!(code(sessions.open("d", after(start, 4))), Some((ErrorCode::RateLimited, Some(1))));
}
#[test]
fn test_waits_round_up_to_whole_seconds() {
    let wait = |duration| rate_limited(duration).retry_after;
    assert_eq!(wait(Duration::ZERO), Some(1));
    assert_eq!(wait(SECOND.saturating_add(Duration::from_millis(1))), Some(2));
    assert_eq!(wait(Duration::from_secs(5000)), Some(MAX_RETRY));
}
