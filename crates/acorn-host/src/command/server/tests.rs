use super::*;

#[test]
fn test_invalid_bind_and_secret_fail_before_process_creation() {
    for (port, secret) in [(0, "token"), (80, "token"), (8001, ""), (8001, "token\n")] {
        assert!(run(Path::new("missing"), "", Protocol::Rpc, port, secret, CancellationToken::new())
            .unwrap_err()
            .contains("port"));
    }
}
