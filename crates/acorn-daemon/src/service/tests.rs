//! Windows service host tests.
use super::*;
use core::sync::atomic::AtomicI32;

static NORMAL_EXIT_CODE: AtomicI32 = AtomicI32::new(exitcode::OK);
static TIMEOUT_EXIT_CODE: AtomicI32 = AtomicI32::new(exitcode::OK);
static UNEXPECTED_EXIT_CODE: AtomicI32 = AtomicI32::new(exitcode::OK);

fn block_until_stop(_config: PathBuf, shutdown: oneshot::Receiver<()>) -> HostResult<()> {
    runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(HostError::Runtime)
        .and_then(|runtime| runtime.block_on(shutdown).map_err(|_| HostError::ShutdownSignal))
}
fn finish_immediately(_config: PathBuf, _shutdown: oneshot::Receiver<()>) -> HostResult<()> {
    Ok(())
}
fn finish_late(_config: PathBuf, _shutdown: oneshot::Receiver<()>) -> HostResult<()> {
    thread::sleep(Duration::from_millis(100));
    Ok(())
}
fn record_normal_exit(code: i32) {
    NORMAL_EXIT_CODE.store(code, Ordering::Release);
}
fn record_timeout_exit(code: i32) {
    TIMEOUT_EXIT_CODE.store(code, Ordering::Release);
}
fn record_unexpected_exit(code: i32) {
    UNEXPECTED_EXIT_CODE.store(code, Ordering::Release);
}
fn wait_for_unexpected_exit() -> i32 {
    let deadline = std::time::Instant::now() + Duration::from_secs(1);
    while UNEXPECTED_EXIT_CODE.load(Ordering::Acquire) == exitcode::OK && std::time::Instant::now() < deadline {
        thread::yield_now();
    }
    UNEXPECTED_EXIT_CODE.load(Ordering::Acquire)
}

#[test]
fn test_host_starts_and_stops_worker() {
    NORMAL_EXIT_CODE.store(exitcode::OK, Ordering::Release);
    let mut host = Host::with(
        PathBuf::from("fixture.jsonc"),
        block_until_stop,
        record_normal_exit,
        Duration::from_secs(1),
    );
    assert!(host.handle(Command::Start).is_ok());
    assert!(host.worker.is_some());
    assert!(host.handle(Command::Stop).is_ok());
    assert!(host.worker.is_none());
    assert_eq!(NORMAL_EXIT_CODE.load(Ordering::Acquire), exitcode::OK);
}
#[test]
fn test_stop_timeout_requests_forced_termination() {
    TIMEOUT_EXIT_CODE.store(exitcode::OK, Ordering::Release);
    let mut host = Host::with(PathBuf::from("fixture.jsonc"), finish_late, record_timeout_exit, Duration::from_millis(1));
    assert!(host.handle(Command::Start).is_ok());
    assert!(matches!(host.handle(Command::Stop), Err(HostError::StopTimedOut)));
    assert_eq!(TIMEOUT_EXIT_CODE.load(Ordering::Acquire), exitcode::SOFTWARE);
}
#[test]
fn test_unexpected_worker_completion_requests_termination() {
    UNEXPECTED_EXIT_CODE.store(exitcode::OK, Ordering::Release);
    let mut host = Host::with(
        PathBuf::from("fixture.jsonc"),
        finish_immediately,
        record_unexpected_exit,
        Duration::from_secs(1),
    );
    assert!(host.handle(Command::Start).is_ok());
    assert_eq!(wait_for_unexpected_exit(), exitcode::SOFTWARE);
}
