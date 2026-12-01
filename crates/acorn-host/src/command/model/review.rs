//! Source-bound native settings replacement after reviewing the existing sync renderer's diff.
use super::{prepare_existing, Target};
use crate::fs::read_text_bounded;
use acorn_cmd::CancellationToken;
use data_encoding::HEXLOWER;
use ring::digest::{digest, SHA256};
use serde_json::{json, Value};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

/// Native-retained original settings and the exact proposed replacement.
pub struct Prepared {
    before: String,
    content: String,
    models: Value,
    path: PathBuf,
}
impl Prepared {
    /// Replace only the unchanged selected file after consent, retaining a digest-named private backup.
    ///
    /// Cancellation is checked before the atomic replacement; a completed replacement returns its receipt.
    pub fn apply(self, review: &str, consent: bool, cancellation: CancellationToken) -> Result<Value, String> {
        let permitted = if consent && review == self.digest() {
            self.unchanged(&cancellation)
        } else {
            Err("Review and confirm this exact configuration update".into())
        };
        permitted.and_then(|()| {
            if self.before==self.content {Ok(json!({"status":"unchanged","path":self.path,"review":review}))}
            else {
                self.path.parent().ok_or_else(||"Selected settings have no parent".to_string())
                    .and_then(|parent|tempfile::NamedTempFile::new_in(parent).map_err(|_|"Cannot stage settings beside the selected file".to_string()))
                    .and_then(|mut staged| {
                        staged.write_all(self.content.as_bytes()).and_then(|()|staged.as_file().sync_all()).map_err(|_|"Cannot stage complete settings".to_string())
                            .and_then(|()|fs::metadata(&self.path).and_then(|metadata|staged.as_file().set_permissions(metadata.permissions())).map_err(|_|"Cannot preserve settings permissions".to_string()))
                            .and_then(|()|self.preserve_backup())
                            .and_then(|()|self.unchanged(&cancellation))
                            .and_then(|()|staged.persist(&self.path).map_err(|_|"Cannot replace settings; the reviewed backup remains available".to_string()))
                            .map(|_|json!({"status":"applied","path":self.path,"backup":self.backup(),"sha256":checksum(self.content.as_bytes()),"review":review}))
                    })
            }
        })
    }
    fn backup(&self) -> PathBuf {
        self.path.with_file_name(format!(
            "{}.acorn-backup-{}",
            self.path.file_name().and_then(|name| name.to_str()).unwrap_or("settings"),
            checksum(self.before.as_bytes())
        ))
    }
    /// Exact source and proposed-content identity, including the native-selected destination.
    pub fn digest(&self) -> String {
        checksum(json!([1, self.path, self.before, self.content]).to_string().as_bytes())
    }
    fn preserve_backup(&self) -> Result<(), String> {
        let path = self.backup();
        if path.exists() {
            regular(&path)
                .and_then(|()| read_text_bounded(&path, 256 * 1024).map_err(|_| "Cannot verify existing settings backup".to_string()))
                .and_then(|content| {
                    if content == self.before {
                        Ok(())
                    } else {
                        Err("Existing settings backup differs; no replacement performed".into())
                    }
                })
        } else {
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            options
                .open(path)
                .and_then(|mut backup| backup.write_all(self.before.as_bytes()).and_then(|()| backup.sync_all()))
                .map_err(|_| "Cannot preserve settings backup; no replacement performed".into())
        }
    }
    /// Prepare an offline merge against native-selected existing settings; do not modify that file.
    pub fn preview(
        companion: &Path,
        digest: &str,
        target: Target,
        models: &[PathBuf],
        path: &Path,
        cancellation: CancellationToken,
    ) -> Result<Self, String> {
        regular(path)
            .and_then(|()| path.canonicalize().map_err(|_| "Cannot resolve selected settings".to_string()))
            .and_then(|path| {
                read_text_bounded(&path, 256 * 1024)
                    .map_err(|_| "Choose UTF-8 settings of at most 256 KiB".to_string())
                    .map(|before| (path, before))
            })
            .and_then(|(path, before)| {
                prepare_existing(companion, digest, target, models, Some(&before), cancellation).and_then(|value| {
                    value
                        .get("content")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                        .ok_or_else(|| "Generated settings unavailable".to_string())
                        .map(|content| Self {
                            before,
                            content,
                            path,
                            models: value.get("models").cloned().unwrap_or(Value::Null),
                        })
                })
            })
    }
    fn unchanged(&self, cancellation: &CancellationToken) -> Result<(), String> {
        if cancellation.is_cancelled() {
            Err("Configuration update cancelled; a prepared backup may remain".into())
        } else {
            regular(&self.path)
                .and_then(|()| read_text_bounded(&self.path, 256 * 1024).map_err(|_| "Cannot verify current settings".to_string()))
                .and_then(|content| {
                    if content == self.before {
                        Ok(())
                    } else {
                        Err("Settings changed since preview; select and review them again".into())
                    }
                })
        }
    }
    /// Displayable original, diff inputs, model references and backup location.
    pub fn view(&self) -> Value {
        json!({"before":self.before,"content":self.content,"filename":self.path.file_name().and_then(|name|name.to_str()),"models":self.models,"path":self.path,"backup":self.backup(),"review":self.digest(),"changed":self.before!=self.content})
    }
}
fn checksum(bytes: &[u8]) -> String {
    HEXLOWER.encode(digest(&SHA256, bytes).as_ref())
}
fn regular(path: &Path) -> Result<(), String> {
    fs::symlink_metadata(path)
        .map_err(|_| "Selected settings are unavailable".to_string())
        .and_then(|metadata| {
            if metadata.file_type().is_file() && !metadata.permissions().readonly() && metadata.len() <= 256 * 1024 {
                Ok(())
            } else {
                Err("Choose a writable regular settings file of at most 256 KiB; symlinks are refused".into())
            }
        })
}

#[cfg(test)]
mod tests;
