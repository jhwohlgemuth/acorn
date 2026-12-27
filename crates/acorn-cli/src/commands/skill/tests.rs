use super::*;
use acorn::util::constants::app::SKILL_PATH;
use std::fs::read_to_string;
use std::path::PathBuf;
use tempfile::tempdir;

/// Files that the Markdown file at `path` links to, relative to its folder.
fn links(path: &Path) -> Vec<PathBuf> {
    let text = read_to_string(path).unwrap();
    let folder = path.parent().unwrap();
    text.split("](")
        .skip(1)
        .filter_map(|rest| rest.split_once(')'))
        .map(|(target, _)| target.split('#').next().unwrap_or_default())
        .filter(|target| !target.is_empty() && !target.contains("://"))
        .map(|target| folder.join(target))
        .collect()
}

#[test]
fn test_write_to_includes_every_file_the_skill_links_to() {
    let folder = tempdir().unwrap();
    SkillAssets::write_to(folder.path()).unwrap();
    let references = links(&folder.path().join(SKILL_PATH));
    assert!(references.iter().any(|path| path.ends_with("new-cli.md")), "{references:?}");
    let further = references.iter().flat_map(|path| links(path)).collect::<Vec<_>>();
    let missing = references.iter().chain(&further).filter(|path| !path.is_file()).collect::<Vec<_>>();
    assert!(missing.is_empty(), "{missing:?}");
}
#[test]
fn test_write_to_replaces_files_from_an_earlier_version() {
    let folder = tempdir().unwrap();
    let skill = folder.path().join(SKILL_PATH);
    SkillAssets::write_to(folder.path()).unwrap();
    let current = read_to_string(&skill).unwrap();
    write(&skill, "old").unwrap();
    SkillAssets::write_to(folder.path()).unwrap();
    assert_eq!(read_to_string(&skill).unwrap(), current);
}
