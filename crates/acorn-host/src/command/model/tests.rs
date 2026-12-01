use super::*;

#[test]
fn test_selection_rejects_empty_nonmodel_and_duplicate_names() {
    assert!(selected(&[]).is_err());
    let directory = tempfile::tempdir().unwrap();
    let first = directory.path().join("model.gguf");
    let other = directory.path().join("other");
    fs::create_dir(&other).unwrap();
    let second = other.join("MODEL.gguf");
    let text = directory.path().join("model.json");
    fs::write(&first, "GGUF").unwrap();
    fs::write(&text, "{}").unwrap();
    fs::write(&second, "GGUF").unwrap();
    assert!(selected(&[text]).is_err());
    assert!(selected(&[first.clone(), second]).is_err());
    assert_eq!(selected(&[first]).unwrap().first().unwrap().1, 4);
}
