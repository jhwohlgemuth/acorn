//! System notifications from Oakley, with its avatar as the picture.
use serde::Deserialize;
use std::{fs, path::Path};
use tauri::Manager;

/// Name of the sender.
const SENDER: &str = "Oakley";
/// Longest notification text, in bytes.
const TEXT_LIMIT: usize = 120;
/// Which drawing of Oakley the notification shows.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Avatar {
    Pixel,
    Smooth,
}
/// A short text from the page, shown under Oakley's name.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NoticeRequest {
    avatar: Avatar,
    text: String,
}
impl Avatar {
    fn file_name(self) -> &'static str {
        match self {
            | Self::Pixel => "oakley-pixel.png",
            | Self::Smooth => "oakley.png",
        }
    }
    fn picture(self) -> &'static [u8] {
        match self {
            | Self::Pixel => include_bytes!("../../../../acorn-web/assets/oakley/notification-pixel.png"),
            | Self::Smooth => include_bytes!("../../../../acorn-web/assets/oakley/notification.png"),
        }
    }
}
impl NoticeRequest {
    /// Show the notification and wait until it is gone. `Ok` tells whether the person clicked it.
    fn show(&self, picture: &Path, identifier: &str) -> Result<bool, String> {
        platform::show(&self.text, picture, identifier)
    }
    /// Plain text only: some Linux desktops read markup in it.
    fn validate(&self) -> Result<(), String> {
        let text = self.text.as_str();
        let is_marked = text.contains(|letter: char| letter.is_control() || "<>&".contains(letter));
        if text.trim().is_empty() || text.len() > TEXT_LIMIT || is_marked {
            Err("The notification text is not valid".into())
        } else {
            Ok(())
        }
    }
}
#[cfg(target_os = "windows")]
mod platform {
    use super::SENDER;
    use core::time::Duration;
    use std::{env, path::Path, sync::mpsc};
    use tauri_winrt_notification::{IconCrop, Toast, ToastDismissalReason};

    /// How long a click still counts. The notification stays in the notification center after its banner is gone.
    const WAIT: Duration = Duration::from_secs(60 * 60);
    /// Windows shows notifications only for installed apps, so a build that runs from the `target` folder borrows PowerShell's name.
    fn sender_id(identifier: &str) -> String {
        let is_installed = env::current_exe().is_ok_and(|path| !path.components().any(|part| part.as_os_str() == "target"));
        String::from(if is_installed { identifier } else { Toast::POWERSHELL_APP_ID })
    }
    pub(super) fn show(text: &str, picture: &Path, identifier: &str) -> Result<bool, String> {
        let (clicked, answer) = mpsc::channel();
        let dismissed = clicked.clone();
        Toast::new(&sender_id(identifier))
            .title(SENDER)
            .text1(text)
            .icon(picture, IconCrop::Square, SENDER)
            .on_activated(move |_| {
                let _ = clicked.send(true);
                Ok(())
            })
            .on_dismissed(move |reason| {
                if reason != Some(ToastDismissalReason::TimedOut) {
                    let _ = dismissed.send(false);
                }
                Ok(())
            })
            .show()
            .map_err(|_| "The system did not show the notification".to_string())
            .map(|()| answer.recv_timeout(WAIT).unwrap_or(false))
    }
}
#[cfg(not(target_os = "windows"))]
mod platform {
    use super::SENDER;
    use notify_rust::Notification;
    use std::path::Path;

    /// macOS shows the app's own icon first and Oakley's picture beside the text.
    #[cfg(target_os = "macos")]
    fn compose(text: &str, picture: &str, identifier: &str) -> Notification {
        // It is set once; later calls keep the first.
        let _ = notify_rust::set_application(identifier);
        Notification::new().summary(SENDER).body(text).image_path(picture).finalize()
    }
    #[cfg(not(target_os = "macos"))]
    fn compose(text: &str, picture: &str, _: &str) -> Notification {
        Notification::new()
            .appname("ACORN")
            .summary(SENDER)
            .body(text)
            .icon(picture)
            .action("default", "Open")
            .finalize()
    }
    pub(super) fn show(text: &str, picture: &Path, identifier: &str) -> Result<bool, String> {
        compose(text, &picture.to_string_lossy(), identifier)
            .show()
            .map_err(|_| "The system did not show the notification".to_string())
            .map(|notice| {
                let mut is_clicked = false;
                notice.wait_for_action(|action| is_clicked = action == "default");
                is_clicked
            })
    }
}
/// Show a system notification from Oakley. It answers once the notification is gone, and brings the main window to the front if the person clicked it.
#[tauri::command]
pub(crate) async fn notify_person(app: tauri::AppHandle, request: NoticeRequest) -> Result<bool, String> {
    let identifier = app.config().identifier.clone();
    let prepared = request
        .validate()
        .and_then(|()| app.path().app_cache_dir().map_err(|_| "Cannot locate the cache folder".to_string()))
        .and_then(|folder| {
            let picture = folder.join(request.avatar.file_name());
            fs::create_dir_all(&folder)
                .and_then(|()| fs::write(&picture, request.avatar.picture()))
                .map(|()| picture)
                .map_err(|_| "Cannot prepare the notification picture".to_string())
        });
    let result = match prepared {
        | Ok(picture) => {
            let worker = tauri::async_runtime::spawn_blocking(move || request.show(&picture, &identifier));
            let shown = worker.await.map_err(|_| "Notification worker stopped".to_string());
            shown.and_then(core::convert::identity)
        }
        | Err(why) => Err(why),
    };
    if let (Ok(true), Some(window)) = (&result, app.get_webview_window("main")) {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    result
}

#[cfg(test)]
mod tests;
