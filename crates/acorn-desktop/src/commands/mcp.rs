//! Native-selected MCP configurations and consented named operations.
use super::ChatState;
use crate::credentials::{self, Kind, NativeStore, Scope};
use acorn_cmd::CancellationToken;
use acorn_host::{
    command::mcp::{self, Configuration, Operation},
    fs,
};
use secrecy::ExposeSecret;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Mutex;
use tauri::{Manager, State};

#[derive(Default)]
pub(crate) struct ConfigurationState(Mutex<Selection>);
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    id: u64,
    consent: bool,
    offline: bool,
    credential_profile: Option<String>,
    operation: Operation,
}
#[derive(Default)]
struct Selection {
    generation: u64,
    configuration: Option<Configuration>,
}
impl Selection {
    fn replace(&mut self, configuration: Configuration) -> Result<u64, String> {
        self.generation
            .checked_add(1)
            .ok_or_else(|| "MCP selection limit reached; restart the app".into())
            .inspect(|&id| {
                self.generation = id;
                self.configuration = Some(configuration);
            })
    }
    fn selected(&self, id: u64) -> Result<Configuration, String> {
        self.configuration
            .as_ref()
            .filter(|_| id == self.generation)
            .cloned()
            .ok_or_else(|| "MCP configuration changed; select the current server again".into())
    }
}
#[tauri::command]
pub(crate) async fn run_mcp(
    app: tauri::AppHandle,
    state: State<'_, ChatState>,
    configurations: State<'_, ConfigurationState>,
    request: Request,
) -> Result<Value, String> {
    let prepared = if !request.consent {
        Err("Confirm sharing the displayed tool arguments with this server".into())
    } else {
        configurations
            .0
            .lock()
            .map_err(|_| "MCP selection is unavailable".to_string())
            .and_then(|selection| selection.selected(request.id))
    }
    .and_then(|configuration| {
        state
            .0
            .lock()
            .map_err(|_| "Operation state is unavailable".to_string())
            .and_then(|mut active| {
                if active.is_some() {
                    Err("Another native operation is already running".into())
                } else {
                    let token = CancellationToken::new();
                    *active = Some(token.clone());
                    Ok((configuration, token))
                }
            })
    });
    match prepared {
        | Err(error) => Err(error),
        | Ok((configuration, cancellation)) => {
            let result = match app.path().resource_dir() {
                | Err(_) => Err("Cannot locate the bundled companion".into()),
                | Ok(directory) => tauri::async_runtime::spawn_blocking(move || {
                    let secret = match request.credential_profile {
                        | Some(profile) => configuration
                            .origin(request.operation.server())
                            .and_then(|origin| origin.ok_or_else(|| "Saved endpoint credentials apply only to MCP HTTP servers".to_string()))
                            .and_then(|origin| {
                                credentials::load(
                                    &NativeStore,
                                    Scope {
                                        kind: Kind::Endpoint,
                                        origin,
                                        profile,
                                    },
                                )
                            })
                            .map(Some),
                        | None => Ok(None),
                    };
                    secret.and_then(|secret| {
                        mcp::run(
                            &directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" }),
                            option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                            &configuration,
                            &request.operation,
                            request.offline,
                            secret.as_ref().map(ExposeSecret::expose_secret),
                            cancellation,
                        )
                    })
                })
                .await
                .map_err(|_| "MCP worker stopped".to_string())
                .and_then(core::convert::identity),
            };
            if let Ok(mut active) = state.0.lock() {
                *active = None;
            }
            result
        }
    }
}
#[tauri::command]
pub(crate) async fn select_mcp_configuration(state: State<'_, ConfigurationState>, trusted: bool) -> Result<Value, String> {
    if !trusted {
        Err("Confirm that you trust the selected configuration's processes and servers".into())
    } else {
        match rfd::AsyncFileDialog::new()
            .set_title("Select trusted ACRE JSON configuration for MCP")
            .add_filter("ACRE JSON", &["json"])
            .pick_file()
            .await
        {
            | None => Ok(Value::Null),
            | Some(file) => {
                let path = file.path().to_path_buf();
                let name = file.file_name();
                let prepared = tauri::async_runtime::spawn_blocking(move || {
                    fs::read_text_bounded(&path, 256 * 1024)
                        .map_err(|_| "Cannot read selected MCP configuration (maximum 256 KiB)".to_string())
                        .and_then(|content| Configuration::parse(&content))
                })
                .await
                .map_err(|_| "MCP configuration worker stopped".to_string())
                .and_then(core::convert::identity);
                prepared.and_then(|configuration| {
                    let servers = configuration.describe();
                    servers.and_then(|servers| {
                        state
                            .0
                            .lock()
                            .map_err(|_| "MCP selection is unavailable".to_string())
                            .and_then(|mut selection| selection.replace(configuration))
                            .map(|id| json!({"id":id,"name":name,"servers":servers}))
                    })
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_configuration_replacement_invalidates_old_handle() {
        let configuration =
            Configuration::parse(r#"{"mcp":{"fixture":{"transport":{"type":"child-process","command":"acorn"},"allowed":{"echo":{}}}}}"#).unwrap();
        let mut state = Selection::default();
        assert!(state.selected(0).is_err());
        let first = state.replace(configuration.clone()).unwrap();
        assert!(state.selected(first).is_ok());
        let second = state.replace(configuration).unwrap();
        assert!(state.selected(first).is_err());
        assert!(state.selected(second).is_ok());
    }
    #[test]
    fn test_mcp_request_rejects_extra_authority() {
        let request = json!({"id":1,"consent":true,"offline":false,"credential_profile":null,"operation":{"kind":"list","server":"fixture"},"config":"/tmp/untrusted"});
        assert!(serde_json::from_value::<Request>(request).is_err());
        assert!(
            serde_json::from_value::<Operation>(json!({"kind":"call","server":"fixture","tool":"write","arguments":{},"allow_mutation":true}))
                .is_err()
        );
    }
}
