//! Native service selection and pinned daemon lifecycle boundary.
use super::ChatState;
use acorn_cmd::CancellationToken;
use acorn_host::command::daemon::service::{self, Action, Request};
use serde_json::Value;
use std::ffi::OsStr;
use tauri::{Manager, State};

#[tauri::command]
pub(crate) async fn control_daemon_service(app: tauri::AppHandle, state: State<'_, ChatState>, request: Request) -> Result<Option<Value>, String> {
    #[cfg(target_os = "linux")]
    let bundle = app.env().appimage.or(app.env().appdir);
    #[cfg(not(target_os = "linux"))]
    let bundle: Option<std::ffi::OsString> = None;
    let prepared = validate_bundle_request(&request, bundle.as_deref()).and_then(|()| {
        state
            .0
            .lock()
            .map_err(|_| "Operation state unavailable".to_string())
            .and_then(|mut active| {
                if active.is_some() {
                    Err("Another native operation is already running".into())
                } else {
                    let token = CancellationToken::new();
                    *active = Some(token.clone());
                    Ok(token)
                }
            })
    });
    match prepared {
        | Ok(token) => {
            let selection = if request.action == Action::Install {
                rfd::AsyncFileDialog::new()
                    .set_title("Select private ACRE daemon configuration")
                    .add_filter("ACRE configuration", &["json", "jsonc"])
                    .pick_file()
                    .await
                    .map(|file| file.path().to_path_buf())
            } else {
                None
            };
            let result = if request.action == Action::Install && selection.is_none() {
                Ok(None)
            } else {
                match app.path().resource_dir() {
                    | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                        let daemon = directory.join("companion").join(if cfg!(windows) { "acornd.exe" } else { "acornd" });
                        service::run(
                            &daemon,
                            option_env!("ACORN_DAEMON_SHA256").unwrap_or(""),
                            &request,
                            selection.as_deref(),
                            token,
                        )
                        .map(Some)
                    })
                    .await
                    .map_err(|_| "Daemon service worker stopped".to_string())
                    .and_then(core::convert::identity),
                    | Err(_) => Err("Cannot locate the bundled daemon".into()),
                }
            };
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
fn validate_bundle_request(request: &Request, appimage: Option<&OsStr>) -> Result<(), String> {
    request.validate().and_then(|()| {
        if request.action == Action::Install && appimage.is_some() {
            Err("Daemon service installation is unavailable from an AppImage because its mount is temporary. Install acornd in a permanent location and run acornd install --config <path> there.".into())
        } else {
            Ok(())
        }
    })
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests;
