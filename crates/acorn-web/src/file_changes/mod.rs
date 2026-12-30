//! Renaming and deleting single workspace files.
use crate::session::{valid_path, SuppliedFile, Workspace};
use crate::source_name::source_key;
use crate::util::constants::session::FILE_NAME_LIMIT;

impl Workspace {
    /// This workspace with the file at `path` called `name` in the same folder, and the file's new path.
    ///
    /// `name` has no extension: the file keeps its own, so its type never changes. Typing that extension anyway does not repeat it.
    /// The selection and the validation result follow the file. Fails when the name is empty, not a plain file name, too long or taken.
    pub fn with_renamed_file(&self, path: &str, name: &str) -> Result<(Self, String), String> {
        let (_, extension) = name_parts(path);
        let typed = name.trim();
        let repeated = typed.len().checked_sub(extension.len()).and_then(|at| typed.split_at_checked(at));
        let wanted = match repeated {
            | Some((stem, end)) if end.eq_ignore_ascii_case(extension) => stem.trim_end(),
            | _ => typed,
        };
        let target = match path.rsplit_once('/') {
            | Some((directory, _)) => format!("{directory}/{wanted}{extension}"),
            | None => format!("{wanted}{extension}"),
        };
        let loaded = self.files.iter().find(|file| file.path == path);
        let short = wanted.chars().count() <= FILE_NAME_LIMIT;
        let named = wanted.contains(|character: char| character != '.');
        let plain = !wanted.contains(['/', '\\']);
        match loaded {
            | None => Err("This file is no longer loaded.".into()),
            | Some(_) if !named => Err("Enter a file name.".into()),
            | Some(_) if !plain => Err("Enter a file name without slashes.".into()),
            | Some(_) if !short => Err(format!("Use at most {FILE_NAME_LIMIT} characters.")),
            | Some(_) if !valid_path(&target) => Err("This name cannot be used. Try another one.".into()),
            | Some(_) if target != path && self.files.iter().any(|other| other.path == target) => {
                Err(format!("{wanted}{extension} already exists in this folder."))
            }
            | Some(_) if target == path => Ok((self.clone(), target)),
            | Some(file) => {
                let kept = self.validations.get(path).cloned();
                let selected = self.selected.as_deref() == Some(path);
                let renamed = SuppliedFile {
                    path: target.clone(),
                    content: file.content.clone(),
                };
                self.without_file(path).with_file(renamed).map(|mut next| {
                    next.names.clone_from(&self.names);
                    next.validations.extend(kept.map(|result| (target.clone(), result)));
                    next.selected = if selected { Some(target.clone()) } else { next.selected };
                    (next, target)
                })
            }
        }
    }
    /// This workspace without the file at `path` and its validation result; nothing is selected in its place.
    ///
    /// The name of a local source goes with its last file.
    pub fn without_file(&self, path: &str) -> Self {
        let key = source_key(path);
        let files = self.files.iter().filter(|file| file.path != path).cloned().collect::<Vec<_>>();
        let emptied = !self.buckets.contains_key(key) && !files.iter().any(|file| source_key(&file.path) == key);
        let mut next = Self { files, ..self.clone() };
        next.validations.remove(path);
        next.selected = next.selected.filter(|selected| selected != path);
        if emptied {
            next.names.remove(key);
        }
        next
    }
}
/// The name of the file at `path` and its extension, which starts with the dot and is empty when there is none.
pub fn name_parts(path: &str) -> (&str, &str) {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rfind('.').map_or((name, ""), |dot| name.split_at(dot))
}

#[cfg(test)]
mod tests;
