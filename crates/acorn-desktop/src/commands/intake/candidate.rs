//! Native-only database selection and one-use draft admission reviews.
use super::ChatState;
use acorn_host::{command::intake::candidate, fs::file_checksum};
use serde_json::{json, Value};
use std::{path::PathBuf, sync::Mutex};
use tauri::{Manager, State};

#[derive(Default)]
pub(crate) struct CandidateState(Mutex<(u64, Option<Review>)>);
struct Review {
    database: PathBuf,
    database_digest: String,
    draft: Value,
    id: u64,
    proposal: Value,
}
#[tauri::command]
pub(crate) async fn review_candidate(
    app: tauri::AppHandle,
    active: State<'_, ChatState>,
    state: State<'_, CandidateState>,
    draft: Option<Value>,
    id: Option<u64>,
    consent: bool,
) -> Result<Value, String> {
    let valid = match (&draft, id, consent) {
        | (Some(draft), None, false) => candidate::validate(draft),
        | (None, Some(_), true) => Ok(()),
        | _ => Err("Preview a draft or explicitly authorize its retained review".into()),
    };
    match valid.and_then(|()| active.claim()) {
        | Ok(token) => {
            let selected = match draft {
                | Some(draft) => {
                    if let Ok(mut cache) = state.0.lock() {
                        cache.1 = None;
                    }
                    let file = rfd::AsyncFileDialog::new()
                        .set_title("Select existing SQLite candidate database")
                        .add_filter("SQLite database", &["db", "sqlite", "sqlite3"])
                        .pick_file()
                        .await;
                    file.map(|file| {
                        let database = file.path().to_path_buf();
                        std::fs::symlink_metadata(&database)
                            .map_err(|_| "Database is unavailable".to_string())
                            .and_then(|metadata| {
                                if metadata.file_type().is_file() && metadata.len() <= 128 * 1024 * 1024 {
                                    Ok(())
                                } else {
                                    Err("Choose a regular SQLite database of at most 128 MiB".into())
                                }
                            })
                            .and_then(|()| {
                                file_checksum(&database, None)
                                    .map(|digest| digest.checksum_value)
                                    .map_err(|_| "Cannot bind the selected database".to_string())
                            })
                            .map(|database_digest| Review {
                                database,
                                database_digest,
                                draft,
                                id: 0,
                                proposal: Value::Null,
                            })
                    })
                    .transpose()
                }
                | None => state
                    .0
                    .lock()
                    .map_err(|_| "Candidate review unavailable".to_string())
                    .and_then(|mut cache| {
                        if cache.1.as_ref().is_some_and(|review| Some(review.id) == id) {
                            Ok(cache.1.take())
                        } else {
                            Err("Select and review the candidate again".into())
                        }
                    }),
            };
            let result = match selected {
                | Ok(None) => Ok(Value::Null),
                | Ok(Some(review)) => match app.path().resource_dir() {
                    | Ok(directory) => {
                        let result = tauri::async_runtime::spawn_blocking(move || {
                            let companion = directory.join("companion").join(if cfg!(windows) { "acorn.exe" } else { "acorn" });
                            file_checksum(&review.database, None)
                                .map(|digest| digest.checksum_value)
                                .map_err(|_| "Selected database is unavailable".to_string())
                                .and_then(|digest| {
                                    if digest != review.database_digest {
                                        Err("Database changed; preview the draft again".into())
                                    } else {
                                        candidate::run(
                                            &companion,
                                            option_env!("ACORN_COMPANION_SHA256").unwrap_or(""),
                                            &review.database,
                                            &review.draft,
                                            consent.then_some(&review.proposal),
                                            token,
                                        )
                                        .map(|value| (review, value))
                                    }
                                })
                        })
                        .await
                        .map_err(|_| "Candidate worker stopped; inspect the database before retrying".to_string())
                        .and_then(core::convert::identity);
                        result.and_then(|(mut review,value)| {
                                if consent {Ok(json!({"receipt":value}))}
                                else {state.0.lock().map_err(|_|"Cannot retain candidate review".to_string()).and_then(|mut cache| {
                                    cache.0.checked_add(1).ok_or_else(||"Candidate review limit reached".to_string()).map(|id| {
                                        cache.0=id;review.id=id;review.proposal=value.clone();
                                        let result=json!({"id":id,"database":review.database.file_name().and_then(|name|name.to_str()).unwrap_or("selected database"),"review":value});
                                        cache.1=Some(review);result
                                    })
                                })}
                            })
                    }
                    | Err(_) => Err("Cannot locate bundled companion".into()),
                },
                | Err(why) => Err(why),
            };
            if let Ok(mut operation) = active.0.lock() {
                *operation = None;
            }
            result
        }
        | Err(why) => Err(why),
    }
}
