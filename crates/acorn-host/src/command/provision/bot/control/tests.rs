use super::*;

#[test]
fn test_ownership_requires_exact_image_and_readonly_snapshot_mount() {
    let path = PathBuf::from("/private/tmp/bot/configuration.json");
    let value =
        json!({"id":"a".repeat(64),"image":"reviewed-image","mounts":[{"Type":"bind","Source":path,"Destination":"/etc/acorn/.acorn","RW":false}]});
    let owned = Owned::verified("bot", path.clone(), "reviewed-image", "digest", &value, None, None).unwrap();
    assert_eq!(owned.id(), "a".repeat(64));
    assert!(Owned::verified("bot", path.clone(), "other-image", "digest", &value, None, None).is_err());
    let mut writable = value.clone();
    *writable.pointer_mut("/mounts/0/RW").unwrap() = json!(true);
    assert!(Owned::verified("bot", path, "reviewed-image", "digest", &writable, None, None).is_err());
    assert!(owned
        .control(Action::Stop, false, CancellationToken::new())
        .unwrap_err()
        .contains("Confirm"));
    assert!(owned
        .control(Action::Start, true, CancellationToken::new())
        .unwrap_err()
        .contains("unavailable"));
}
