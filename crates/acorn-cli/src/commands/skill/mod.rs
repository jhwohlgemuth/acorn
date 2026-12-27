use crate::cli::Void;
use acorn::util::constants::app::{APPLICATION, ORGANIZATION, QUALIFIER, SKILL_CLIPBOARD_PROMPT, SKILL_FILENAME};
use acorn_host::terminal::Label;
use arboard::Clipboard;
use color_eyre::eyre::eyre;
use directories::ProjectDirs;
use rust_embed::Embed;
use std::fs::{create_dir_all, write};
use std::path::Path;
use tracing::{info, warn};

/// Folder of the ACORN skill among the embedded skills.
const SKILL_FOLDER: &str = APPLICATION;
#[derive(Embed)]
#[folder = "assets/skills/"]
struct SkillAssets;
impl SkillAssets {
    /// Write every file of the ACORN skill below `folder`, because `SKILL.md` links to the others.
    fn write_to(folder: &Path) -> Void {
        SkillAssets::iter()
            .filter(|name| Path::new(name.as_ref()).starts_with(SKILL_FOLDER))
            .filter_map(|name| SkillAssets::get(&name).map(|asset| (folder.join(name.as_ref()), asset)))
            .try_for_each(|(path, asset)| {
                path.parent()
                    .map_or(Ok(()), create_dir_all)
                    .map_err(|why| eyre!("Failed to create skill directory — {why}"))
                    .and_then(|()| write(&path, asset.data.as_ref()).map_err(|why| eyre!("Failed to write skill file {} — {why}", path.display())))
            })
    }
}
pub fn run() -> Void {
    let result = match ProjectDirs::from(QUALIFIER, ORGANIZATION, APPLICATION) {
        | Some(dirs) => {
            let folder = dirs.cache_dir().join("skills");
            println!("{}", folder.join(SKILL_FOLDER).join(SKILL_FILENAME).to_string_lossy());
            SkillAssets::write_to(&folder)
        }
        | None => Err(eyre!("Failed to resolve project directories")),
    };
    match Clipboard::new().and_then(|mut clipboard| clipboard.set_text(SKILL_CLIPBOARD_PROMPT)) {
        | Ok(()) => info!("{} Agent prompt copied to clipboard", Label::pass()),
        | Err(err) => warn!("{} Clipboard unavailable: {err}", Label::fail()),
    }
    result
}

#[cfg(test)]
mod tests;
