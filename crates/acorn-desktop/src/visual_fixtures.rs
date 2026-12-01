//! Opt-in macOS fixture control over a private local directory, without a listener.
use alloc::sync::Arc;
use color_eyre::eyre::{eyre, Result};
use core::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use ring::rand::{SecureRandom, SystemRandom};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    env, fs,
    io::Write,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    thread,
};
use tauri::{webview::PageLoadEvent, Builder, Context, Manager, WebviewWindow, Wry};

const IDENTIFIER: &str = "gov.ornl.acorn.visual-fixtures";
const MAX_REQUEST_BYTES: usize = 1_048_576;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    id: u64,
    #[serde(default)]
    focus: bool,
    script: String,
    #[serde(default)]
    position: Option<[i32; 2]>,
    #[serde(default)]
    size: Option<[u32; 2]>,
}

fn directory(path: &Path) -> Result<PathBuf> {
    fs::symlink_metadata(path).map_err(Into::into).and_then(|metadata| {
        if !path.is_absolute() || !metadata.is_dir() || metadata.file_type().is_symlink() || metadata.permissions().mode() & 0o777 != 0o700 {
            Err(eyre!("Fixture directory must be an absolute, private 0700 directory"))
        } else {
            fs::canonicalize(path).map_err(Into::into)
        }
    })
}

fn parse_request(bytes: &[u8]) -> Result<Request> {
    if bytes.len() > MAX_REQUEST_BYTES {
        Err(eyre!("Fixture request exceeds one MiB"))
    } else {
        serde_json::from_slice(bytes).map_err(Into::into)
    }
}

fn process_request(window: &WebviewWindow, root: &Path) -> Result<()> {
    let path = root.join("request.json");
    fs::symlink_metadata(&path)
        .map_err(Into::into)
        .and_then(|metadata| {
            if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() > MAX_REQUEST_BYTES as u64 {
                Err(eyre!("Fixture request must be a bounded regular file"))
            } else {
                fs::read(&path).map_err(Into::into)
            }
        })
        .and_then(|bytes| parse_request(&bytes))
        .and_then(|request| {
            let resized = match request.size {
                | Some([width, height]) if (360..=4096).contains(&width) && (480..=4096).contains(&height) => {
                    window.set_size(tauri::LogicalSize::new(width, height)).map_err(Into::into)
                }
                | Some(_) => Err(eyre!("Fixture window size is outside supported bounds")),
                | None => Ok(()),
            };
            resized
                .and_then(|()| match request.position {
                    | Some([x, y]) if (0..=4096).contains(&x) && (0..=4096).contains(&y) => {
                        window.set_position(tauri::LogicalPosition::new(x, y)).map_err(Into::into)
                    }
                    | Some(_) => Err(eyre!("Fixture position is outside supported bounds")),
                    | None => Ok(()),
                })
                .and_then(|()| {
                    if request.focus {
                        window
                            .unminimize()
                            .and_then(|()| window.show())
                            .and_then(|()| window.set_focus())
                            .and_then(|()| window.set_cursor_position(tauri::LogicalPosition::new(-20.0, -20.0)))
                            .map_err(Into::into)
                    } else {
                        Ok(())
                    }
                })
                .and_then(|()| fs::remove_file(path).map_err(Into::into))
                .and_then(|()| {
                    let output = root.join(format!("response-{}.json", request.id));
                    let failure = root.join("failure.json");
                    window
                        .eval_with_callback(request.script, move |result| {
                            let value = json!({"id": request.id, "result": result});
                            if let Err(error) = write_new(&output, &value) {
                                let _ = write_new(&failure, &json!({"error":error.to_string()}));
                            }
                        })
                        .map_err(Into::into)
                })
        })
}

/// Run only the isolated debug fixture identity with a fresh native webview profile.
pub(super) fn run(builder: Builder<Wry>, mut context: Context<Wry>) -> Result<()> {
    if !cfg!(debug_assertions) || context.config().identifier != IDENTIFIER {
        Err(eyre!("Visual fixture control requires the isolated debug application identity"))
    } else {
        env::var_os("ACORN_VISUAL_FIXTURE_DIRECTORY")
            .ok_or_else(|| eyre!("Missing ACORN_VISUAL_FIXTURE_DIRECTORY"))
            .and_then(|path| directory(Path::new(&path)))
            .and_then(|root| {
                let mut profile = [0_u8; 16];
                SystemRandom::new()
                    .fill(&mut profile)
                    .map_err(|_| eyre!("Could not create an isolated webview profile"))
                    .and_then(|()| {
                        context
                            .config_mut()
                            .app
                            .windows
                            .first_mut()
                            .ok_or_else(|| eyre!("Missing fixture window"))
                            .map(|window| window.profile_identifier = Some(profile))
                    })
                    .and_then(|()| {
                        let loaded = Arc::new(AtomicBool::new(false));
                        let page_loaded = Arc::clone(&loaded);
                        builder
                            .on_page_load(move |_, payload| page_loaded.store(matches!(payload.event(), PageLoadEvent::Finished), Ordering::SeqCst))
                            .setup(move |app| {
                                let handle = app.handle().clone();
                                let ready = json!({"identifier": IDENTIFIER, "pid": std::process::id(), "profile": profile});
                                write_new(&root.join("ready.json"), &ready)
                                    .map_err(|error| -> Box<dyn core::error::Error> { error.into() })
                                    .map(|()| {
                                        thread::spawn(move || loop {
                                            if loaded.load(Ordering::SeqCst) && root.join("request.json").exists() {
                                                if let Some(window) = handle.get_webview_window("main") {
                                                    if let Err(error) = process_request(&window, &root) {
                                                        let _ = write_new(&root.join("failure.json"), &json!({"error":error.to_string()}));
                                                    }
                                                }
                                            }
                                            thread::sleep(Duration::from_millis(20));
                                        });
                                    })
                            })
                            .run(context)
                            .map_err(Into::into)
                    })
            })
    }
}

fn write_new(path: &Path, value: &Value) -> Result<()> {
    serde_json::to_vec(value).map_err(Into::into).and_then(|bytes| {
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
            .map_err(Into::into)
            .and_then(|mut file| file.write_all(&bytes).map_err(Into::into))
    })
}

#[cfg(test)]
mod tests {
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
}
