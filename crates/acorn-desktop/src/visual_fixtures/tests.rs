use super::*;

#[test]
fn test_fixture_request_rejects_unknown_fields_and_oversized_content() {
    assert!(parse_request(br#"{"id":1,"script":"true","path":"outside"}"#).is_err());
    assert!(parse_request(&vec![b' '; MAX_REQUEST_BYTES + 1]).is_err());
    assert_eq!(parse_request(br#"{"id":7,"script":"true"}"#).unwrap().id, 7);
}
#[test]
fn test_nonprivate_directory_is_rejected() {
    assert!(directory(Path::new("/tmp")).is_err());
    assert!(directory(Path::new("relative")).is_err());
}
