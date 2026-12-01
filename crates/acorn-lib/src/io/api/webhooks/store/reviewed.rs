//! Bounded callback snapshots and exact claims; preview never migrates a database.
use super::{
    eyre, params, to_rfc3339, ApiResult, CallbackResolver, CallbackWorker, ClaimedCallback, Connection, ConnectionExt, HttpService, OperationQueue,
    OperationState, Serialize, Timestamp, Validate,
};
use crate::io::api::webhooks::CallbackDestination;
use ring::digest::{digest, SHA256};
use serde_json::{json, Value};
#[cfg(not(feature = "duckdb"))]
use std::path::PathBuf;

const MAX_CALLBACKS: usize = 64;
const RECEIPT_KIND: &str = "reviewed-callback-v1";
const SELECT_RECORD: &str = "SELECT json_object('key', callback_key, 'destination', destination,
 'payload', CASE WHEN length(CAST(payload_json AS BLOB)) <= 131072 THEN payload_json ELSE NULL END,
 'state', state, 'attempts', attempts, 'available_at', available_at, 'updated_at', updated_at)
 FROM webhook_callbacks";
enum Claim {
    Delivered(Receipt),
    Ready(ClaimedCallback),
}
/// Durable receipt binding a successful reviewed POST to its body and target.
#[derive(Clone, Debug, eserde::Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    /// Exact attempt that received the successful response.
    #[validate(range(min = 1))]
    pub attempt: u32,
    /// Stable callback identity.
    #[validate(length(min = 1, max = 512))]
    pub key: String,
    /// Exact stored body digest.
    #[validate(length(min = 64, max = 64))]
    pub payload_sha256: String,
    /// Successful HTTP response status.
    #[validate(range(min = 200, max = 299))]
    pub status_code: u16,
    /// Exact target URL digest, including any query authentication.
    #[validate(length(min = 64, max = 64))]
    pub target_sha256: String,
}
#[derive(eserde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    attempts: u32,
    available_at: String,
    destination: String,
    key: String,
    payload: String,
    state: String,
    updated_at: String,
}
/// Redacted identity and durable revision of one callback, without its body or URL.
#[derive(Clone, Debug, eserde::Deserialize, Eq, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    /// Attempts completed or currently claimed at review time.
    pub attempts: u32,
    /// Earliest eligible retry time.
    pub available_at: String,
    /// Deployment-owned destination name.
    #[validate(length(min = 1, max = 128))]
    pub destination: String,
    /// Stable callback identity.
    #[validate(length(min = 1, max = 512))]
    pub key: String,
    /// SHA-256 of the exact stored body.
    #[validate(length(min = 64, max = 64))]
    pub payload_sha256: String,
    /// Nonsecret payload identity and size summary.
    pub summary: Value,
    /// Durable state at review time.
    pub state: String,
    /// Durable revision timestamp.
    pub updated_at: String,
}
impl<S: HttpService, R: CallbackResolver> CallbackWorker<S, R> {
    /// Send only the exact reviewed record, or return its matching durable receipt.
    /// Reuses callback transport policy; a failed POST requires a fresh review before retry.
    pub async fn run_reviewed(&self, expected: &Snapshot, target_sha256: &str) -> ApiResult<Receipt> {
        let destination = self
            .resolver
            .resolve(&expected.destination)
            .map_err(|_| eyre!("Callback destination is unavailable"))
            .and_then(|destination| {
                if destination_checksum(&destination) == target_sha256 {
                    Ok(destination)
                } else {
                    Err(eyre!("Callback destination changed; review again"))
                }
            });
        match destination {
            | Ok(destination) => match self.queue.claim_reviewed(expected, target_sha256) {
                | Ok(Claim::Delivered(receipt)) => Ok(receipt),
                | Ok(Claim::Ready(callback)) => match self.send_callback(&callback, &destination).await {
                    | Ok(status_code) => {
                        let receipt = Receipt {
                            attempt: callback.attempts,
                            key: callback.callback_key.clone(),
                            payload_sha256: expected.payload_sha256.clone(),
                            status_code,
                            target_sha256: target_sha256.to_string(),
                        };
                        self.queue.settle_reviewed(callback, &receipt).map(|()| receipt)
                    }
                    | Err(_) => self
                        .queue
                        .fail_callback(callback, "Reviewed callback delivery failed")
                        .and_then(|_| Err(eyre!("Callback delivery failed; review the durable queue before retrying"))),
                },
                | Err(why) => Err(why),
            },
            | Err(why) => Err(why),
        }
    }
}
impl OperationQueue {
    fn claim_reviewed(&self, expected: &Snapshot, target_sha256: &str) -> ApiResult<Claim> {
        self.review_connection(true, |connection| {
            connection.execute_batch("BEGIN IMMEDIATE TRANSACTION").map_err(|_| eyre!("Cannot lock callback review"))
                .and_then(|()| {
                    let result = matching(connection, expected, target_sha256).and_then(|matched| match matched {
                        | Claim::Delivered(receipt) => Ok(Claim::Delivered(receipt)),
                        | Claim::Ready(mut callback) => {
                            let now = to_rfc3339(Timestamp::now());
                            connection.execute("UPDATE webhook_callbacks SET state='running', attempts=attempts+1, claimed_at=?, updated_at=? WHERE callback_key=? AND state=? AND attempts=? AND updated_at=?",
                                params![now, now, expected.key, expected.state, expected.attempts, expected.updated_at])
                                .map_err(|_| eyre!("Cannot claim reviewed callback"))
                                .and_then(|changed| if changed == 1 {
                                    callback.attempts = callback.attempts.saturating_add(1);
                                    Ok(Claim::Ready(callback))
                                } else { Err(eyre!("Callback changed; review again")) })
                        }
                    });
                    finish(connection, result)
                })
        })
    }
    /// Inspect at most 64 currently eligible callbacks without creating or migrating a database.
    pub fn review_callbacks(&self) -> ApiResult<Vec<Snapshot>> {
        self.review_connection(false, |connection| {
            connection
                .prepare(&format!(
                    "{SELECT_RECORD} WHERE state IN ('queued','retryable-failure') AND available_at <= ? ORDER BY created_at,callback_key LIMIT 65"
                ))
                .map_err(|_| eyre!("An initialized callback database is required"))
                .and_then(|mut statement| {
                    statement
                        .query_map(params![to_rfc3339(Timestamp::now())], |row| row.get::<_, String>(0))
                        .map_err(|_| eyre!("Cannot inspect callbacks"))
                        .and_then(|rows| {
                            rows.map(|row| {
                                row.map_err(|_| eyre!("Cannot read callback record"))
                                    .and_then(|text| {
                                        eserde::json::from_str::<Record>(&text)
                                            .map_err(|_| eyre!("Callback body exceeds 128 KiB or has invalid metadata"))
                                    })
                                    .and_then(|record| record.snapshot())
                            })
                            .collect::<ApiResult<Vec<_>>>()
                        })
                })
                .and_then(|rows| {
                    if rows.len() > MAX_CALLBACKS {
                        Err(eyre!("More than 64 callbacks are ready; narrow the queue before desktop delivery"))
                    } else {
                        Ok(rows)
                    }
                })
        })
    }
    #[cfg(not(feature = "duckdb"))]
    fn review_connection<T>(&self, writable: bool, operation: impl FnOnce(&Connection) -> ApiResult<T>) -> ApiResult<T> {
        self.path
            .clone()
            .or_else(|| std::env::var_os("ACORN_DATABASE_PATH").map(PathBuf::from))
            .ok_or_else(|| eyre!("Select an existing callback database"))
            .and_then(|path| {
                if path.is_file() {
                    let flags = if writable {
                        rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE
                    } else {
                        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY
                    };
                    Connection::open_with_flags(path, flags)
                        .map_err(|_| eyre!("Cannot open existing callback database"))
                        .and_then(|connection| operation(&connection))
                } else {
                    Err(eyre!("Select an existing callback database"))
                }
            })
    }
    #[cfg(feature = "duckdb")]
    fn review_connection<T>(&self, _writable: bool, _operation: impl FnOnce(&Connection) -> ApiResult<T>) -> ApiResult<T> {
        Err(eyre!("Reviewed callback delivery currently requires a SQLite operation database"))
    }
    /// Read a reviewed item's durable outcome without claiming, migrating or sending.
    pub fn reviewed_callback_outcome(&self, expected: &Snapshot, target_sha256: &str) -> ApiResult<Value> {
        self.review_connection(false, |connection| {
            current_record(connection, &expected.key)
                .and_then(|record| record.snapshot())
                .and_then(|current| {
                    if current.payload_sha256 != expected.payload_sha256 || current.destination != expected.destination {
                        Ok(json!({"key":expected.key,"state":"changed"}))
                    } else if current.state == "succeeded" {
                        matching(connection, expected, target_sha256).map(|claim| match claim {
                            | Claim::Delivered(receipt) => json!({"key":expected.key,"state":"delivered","receipt":receipt}),
                            | Claim::Ready(_) => json!({"key":expected.key,"state":"changed"}),
                        })
                    } else {
                        let state = match current.state.as_str() {
                            | "queued" => "pending",
                            | "running" => "in-flight",
                            | "retryable-failure" | "terminal-failure" => "failed",
                            | _ => "changed",
                        };
                        Ok(json!({"key":expected.key,"state":state,"attempts":current.attempts}))
                    }
                })
        })
    }
    fn settle_reviewed(&self, callback: ClaimedCallback, receipt: &Receipt) -> ApiResult<()> {
        serde_json::to_string(receipt).map_err(Into::into).and_then(|encoded| {
            self.with_transaction(|connection| {
                let now = to_rfc3339(Timestamp::now());
                connection.execute("UPDATE webhook_callbacks SET state='succeeded',available_at=?,claimed_at=NULL,last_error=NULL,updated_at=? WHERE callback_key=? AND state='running' AND attempts=?",
                    params![now,now,callback.callback_key,callback.attempts]).map_err(Into::into)
                    .and_then(|changed| if changed == 1 {Ok(())} else {Err(eyre!("Callback claim expired before settlement"))})
                    .and_then(|()| connection.execute("INSERT INTO webhook_callback_attempts (callback_key,attempt,status_code,error,attempted_at) VALUES (?,?,?,NULL,?)",
                        params![callback.callback_key,callback.attempts,receipt.status_code,now]).map_err(Into::into))
                    .and_then(|_| connection.execute("INSERT INTO webhook_effects (effect_key,effect_kind,state,result_json,created_at,updated_at) VALUES (?,?,'succeeded',?,?,?) ON CONFLICT(effect_key) DO UPDATE SET result_json=excluded.result_json,state='succeeded',updated_at=excluded.updated_at",
                        params![receipt_key(&callback.callback_key),RECEIPT_KIND,encoded,now,now]).map_err(Into::into))
                    .and_then(|_| connection.record_outcome(OperationState::Succeeded,&now))
            })
        })
    }
    /// Verify a reviewed record without claiming it or changing database state.
    pub fn verify_callback_review(&self, expected: &Snapshot, target_sha256: &str) -> ApiResult<()> {
        self.review_connection(false, |connection| matching(connection, expected, target_sha256).map(|_| ()))
    }
}
impl Record {
    fn snapshot(&self) -> ApiResult<Snapshot> {
        eserde::json::from_str::<Value>(&self.payload)
            .map_err(|_| eyre!("Invalid stored callback body"))
            .and_then(|payload| {
                if self.key.len() > 512 || self.destination.len() > 128 {
                    Err(eyre!("Callback identity exceeds review limits"))
                } else {
                    let submission = payload.get("submissionId").and_then(Value::as_str).filter(|id| {
                        id.len() == 36
                            && id.bytes().enumerate().all(|(i, byte)| {
                                if matches!(i, 8 | 13 | 18 | 23) {
                                    byte == b'-'
                                } else {
                                    byte.is_ascii_hexdigit()
                                }
                            })
                    });
                    let project = payload.get("projectId").filter(|value| {
                        value.is_u64()
                            || value.as_str().is_some_and(|id| {
                                !id.is_empty()
                                    && id.len() <= 128
                                    && id
                                        .bytes()
                                        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'/'))
                            })
                    });
                    let event = payload
                        .get("event")
                        .and_then(Value::as_str)
                        .filter(|event| ["artifact-ready", "failed", "mr-created", "report-no-changes", "review-needed"].contains(event));
                    let snapshot = Snapshot {
                        attempts: self.attempts,
                        available_at: self.available_at.clone(),
                        destination: self.destination.clone(),
                        key: self.key.clone(),
                        payload_sha256: checksum(self.payload.as_bytes()),
                        summary: json!({"bytes": self.payload.len(), "event":event,"projectId":project,"submissionId":submission}),
                        state: self.state.clone(),
                        updated_at: self.updated_at.clone(),
                    };
                    snapshot
                        .validate()
                        .map_err(|_| eyre!("Invalid callback review identity"))
                        .map(|()| snapshot)
                }
            })
    }
}
/// SHA-256 used for exact callback review identities.
pub fn checksum(bytes: &[u8]) -> String {
    digest(&SHA256, bytes).as_ref().iter().map(|byte| format!("{byte:02x}")).collect()
}
fn current_record(connection: &Connection, key: &str) -> ApiResult<Record> {
    connection
        .query_row(&format!("{SELECT_RECORD} WHERE callback_key=?"), params![key], |row| {
            row.get::<_, String>(0)
        })
        .map_err(|_| eyre!("Reviewed callback is unavailable"))
        .and_then(|text| eserde::json::from_str::<Record>(&text).map_err(|_| eyre!("Invalid callback record")))
}
/// Digest the complete resolved URL without exposing its path or authentication query.
pub fn destination_checksum(destination: &CallbackDestination) -> String {
    checksum(destination.parts().0 .0.as_bytes())
}
/// Display only the callback origin; full paths and query parameters remain private.
pub fn destination_origin(destination: &CallbackDestination) -> ApiResult<String> {
    reqwest::Url::parse(&destination.parts().0 .0)
        .map(|url| url.origin().ascii_serialization())
        .map_err(|_| eyre!("Invalid callback destination"))
}
fn finish<T>(connection: &Connection, result: ApiResult<T>) -> ApiResult<T> {
    match result {
        | Ok(value) => connection.execute_batch("COMMIT").map(|()| value).map_err(Into::into),
        | Err(why) => {
            let _rollback = connection.execute_batch("ROLLBACK");
            Err(why)
        }
    }
}
fn matching(connection: &Connection, expected: &Snapshot, target_sha256: &str) -> ApiResult<Claim> {
    current_record(connection, &expected.key)
        .and_then(|record| record.snapshot().map(|snapshot| (record, snapshot)))
        .and_then(|(record, snapshot)| {
            let completed_callback = snapshot.state == "succeeded"
                && snapshot.key == expected.key
                && snapshot.payload_sha256 == expected.payload_sha256
                && snapshot.destination == expected.destination;
            let ready_callback = snapshot == *expected
                && matches!(snapshot.state.as_str(), "queued" | "retryable-failure")
                && snapshot.available_at <= to_rfc3339(Timestamp::now());
            if completed_callback {
                connection
                    .query_row(
                        "SELECT result_json FROM webhook_effects WHERE effect_key=? AND effect_kind=? AND state='succeeded'",
                        params![receipt_key(&expected.key), RECEIPT_KIND],
                        |row| row.get::<_, String>(0),
                    )
                    .map_err(|_| eyre!("Prior delivery has no matching reviewed receipt; do not resend automatically"))
                    .and_then(|text| eserde::json::from_str::<Receipt>(&text).map_err(|_| eyre!("Invalid delivery receipt")))
                    .and_then(|receipt| receipt.validate().map_err(|_| eyre!("Invalid delivery receipt")).map(|()| receipt))
                    .and_then(|receipt| {
                        let matching_callback_receipt = receipt.key == expected.key
                            && receipt.attempt == snapshot.attempts
                            && receipt.payload_sha256 == expected.payload_sha256
                            && receipt.target_sha256 == target_sha256;
                        if matching_callback_receipt {
                            Ok(Claim::Delivered(receipt))
                        } else {
                            Err(eyre!("Prior delivery receipt does not match this review"))
                        }
                    })
            } else if ready_callback {
                Ok(Claim::Ready(ClaimedCallback {
                    attempts: record.attempts,
                    callback_key: record.key,
                    destination: record.destination,
                    payload_json: record.payload,
                }))
            } else {
                Err(eyre!("Callback changed or is no longer eligible; review again"))
            }
        })
}
fn receipt_key(key: &str) -> String {
    format!("reviewed-callback:{}", checksum(key.as_bytes()))
}
