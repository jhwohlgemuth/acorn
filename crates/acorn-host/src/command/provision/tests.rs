use super::*;

#[test]
fn test_failed_or_cancelled_copy_preserves_destination() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("source");
    let destination = directory.path().join("destination");
    fs::write(&source, "bundle").unwrap();
    fs::write(&destination, "original").unwrap();
    assert!(save(&source, &destination, 2, &CancellationToken::new()).is_err());
    assert_eq!(fs::read_to_string(&destination).unwrap(), "original");
    let cancellation = CancellationToken::new();
    cancellation.cancel();
    assert!(save(&source, &destination, 20, &cancellation).is_err());
    assert_eq!(fs::read_to_string(&destination).unwrap(), "original");
    assert_eq!(save(&source, &destination, 20, &CancellationToken::new()).unwrap(), 6);
    assert_eq!(fs::read_to_string(destination).unwrap(), "bundle");
}
