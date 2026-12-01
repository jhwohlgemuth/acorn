//! Bounded remote capture and exact local admission without starting intake workers.
use crate::io::write_stdout;
use acorn::io::api::{
    gitlab::{self, bot::intake, service},
    powerautomate::jsonl::reviewed,
    webhooks::store::{reviewed::checksum, EnqueueStatus, IntakeRecord, OperationQueue},
    Configuration,
};
use acorn::io::config::ApplicationConfiguration;
use acorn_schema::validation::Validate;
use alloc::collections::{BTreeMap, BTreeSet};
use color_eyre::eyre::{eyre, Result};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const LIMIT: u64 = 4 * 1024 * 1024;
#[derive(Clone, eserde::Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Candidate {
    id: String,
    label: String,
    disabled_reason: Option<String>,
    kind: String,
    evidence: Value,
    payload: Value,
}
struct Context {
    binding: String,
    database: PathBuf,
    document: ApplicationConfiguration,
    options: gitlab::Options,
    source: Value,
}
#[derive(eserde::Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    plan: Plan,
    sha256: String,
}
#[derive(eserde::Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    binding: String,
    created: u64,
    records: Vec<Candidate>,
    source: Value,
    version: u8,
}
impl Context {
    fn read(config: &Path, origin: &str, kind: &str, after: &str, before: &str) -> Result<Self> {
        acorn_host::command::intake::remote::capture_domain(origin).map_err(|why|eyre!("{why}"))
        .and_then(|domain| {
            let dates = after.parse::<jiff::civil::Date>().ok().zip(before.parse::<jiff::civil::Date>().ok());
            if !matches!(kind,"jsonl"|"notes") || (kind=="notes" && !dates.is_some_and(|(start,end)|start<end && start.until(end).is_ok_and(|span|span.get_days()<=31))) {
                Err(eyre!("Choose jsonl or notes; notes require an increasing YYYY-MM-DD window of at most 31 days"))
            } else { Ok(domain) }
        }).and_then(|domain| read(config,256*1024).and_then(|content|ApplicationConfiguration::parse(&content).map(|document|(domain,content,document))))
        .and_then(|(domain,content,document)|document.validate().map_err(Into::into).map(|()|(domain,content,document)))
        .and_then(|(domain,content,document)| {
            let source=document.power_automate().ok_or_else(||eyre!("PowerAutomate configuration is required")).and_then(|settings|settings.gitlab_project_id().and_then(|project| {
                if kind=="jsonl" && settings.intake.is_none() {Err(eyre!("Configure the JSONL inbox before capture"))}
                else {Ok((project,json!({"origin":origin,"project":project,"kind":kind,"after":after,"before":before,"inbox":if kind=="jsonl"{serde_json::to_value(&settings.intake).ok()}else{None}})))}
            }));
            source.and_then(|(project,source)|env::var_os("ACORN_DATABASE_PATH").map(PathBuf::from).ok_or_else(||eyre!("Select an existing operation database"))
                .and_then(|database|database_identity(&database).and_then(|identity|database.canonicalize().map_err(Into::into).map(|path|(path,identity))))
                .and_then(|(database,identity)|config.canonicalize().map_err(Into::into).map(|config|(database,identity,config)))
                .map(|(database,identity,config)|Context {binding:checksum(json!([config,checksum(content.as_bytes()),identity,source]).to_string().as_bytes()),database,document,
                    options:gitlab::Options::from_env().with_domain(domain).with_identifier(project.to_string()),source}))
        })
    }
}
impl Envelope {
    fn view(&self) -> Value {
        json!({"sha256":self.sha256,"source":self.plan.source,"expires":self.plan.created.saturating_add(900),"records":self.plan.records.iter().map(|record|json!({"id":record.id,"label":record.label,"kind":record.kind,"evidence":record.evidence,"disabled_reason":record.disabled_reason,"sha256":checksum(record.payload.to_string().as_bytes())})).collect::<Vec<_>>()})
    }
}
impl Envelope {
    fn selection(&self, digest: &str, binding: &str, ids: &[String], time: u64) -> Result<Vec<Candidate>> {
        serde_json::to_vec(&self.plan).map_err(Into::into).and_then(|bytes| {
            let stale_capture_review = self.plan.version != 1
                || self.sha256 != digest
                || checksum(&bytes) != digest
                || self.plan.binding != binding
                || time < self.plan.created
                || time.saturating_sub(self.plan.created) > 900;
            if stale_capture_review {
                Err(eyre!("Capture expired or its source, configuration or database changed; capture again"))
            } else if ids.is_empty() || ids.len() > 500 || ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
                Err(eyre!("Select 1–500 distinct captured items"))
            } else {
                ids.iter()
                    .map(|id| {
                        self.plan
                            .records
                            .iter()
                            .find(|record| record.id == *id && record.disabled_reason.is_none())
                            .cloned()
                            .ok_or_else(|| eyre!("Selected item is absent or cannot be admitted"))
                    })
                    .collect()
            }
        })
    }
}
/// Admit only an exact retained selection; checkpoint each durable result without running workers.
pub fn admit(config: &Path, review: &Path, digest: &str, ids: &[String], receipts: &Path, consent: bool) -> Result<()> {
    let ready = if consent {
        read(review, LIMIT).and_then(|text| eserde::json::from_str::<Envelope>(&text).map_err(Into::into))
    } else {
        Err(eyre!("Exact selection admission requires --yes"))
    };
    ready.and_then(|envelope| {
        let source=&envelope.plan.source;
        let field=|name|source.get(name).and_then(Value::as_str).unwrap_or_default();
        Context::read(config,field("origin"),field("kind"),field("after"),field("before")).and_then(|context|now().and_then(|time|envelope.selection(digest,&context.binding,ids,time)).map(|selected|(context,selected)))
    }).and_then(|(context,selected)| {
        let queue=OperationQueue::from(context.database);
        let selection=checksum(json!([digest,ids]).to_string().as_bytes());
        let mut states=BTreeMap::<String,&str>::new();
        let result=|states: &BTreeMap<String,&str>|json!({"capture":digest,"selection":selection,"records":ids.iter().map(|id|json!({"id":id,"status":states.get(id).copied().unwrap_or("not-attempted")})).collect::<Vec<_>>()});
        create(receipts,result(&states).to_string().as_bytes()).and_then(|()| {
            let mut failed=false;
            for record in &selected {
                if !failed {
                    states.insert(record.id.clone(),"uncertain");
                    let outcome=journal(receipts,&result(&states)).and_then(|()|match record.kind.as_str() {
                        | "jsonl"=>serde_json::from_value::<IntakeRecord>(record.payload.clone()).map_err(Into::into).and_then(|record| {
                            let previous=match &record.operation_key {Some(key)=>queue.intake_admission(key),None=>Ok(None)};
                            previous.and_then(|previous|reviewed::admit_record(&queue,&record).map(|_|if previous.is_some(){"unchanged"}else{"admitted"}))
                        }),
                        | "notes"=>serde_json::from_value::<gitlab::EventDetails>(record.payload.clone()).map_err(Into::into).and_then(|event|intake::admit_note(&queue,&event)).map(|status|if status==EnqueueStatus::Inserted {"admitted"} else {"unchanged"}),
                        | _=>Err(eyre!("Unsupported captured item")),
                    });
                    match outcome {Ok(status)=>{states.insert(record.id.clone(),status);},Err(_)=>{states.insert(record.id.clone(),"failed");failed=true;}}
                    if journal(receipts,&result(&states)).is_err() {failed=true;}
                }
            }
            output(&result(&states))
        })
    })
}
/// Capture one complete bounded source into a new private file, without queue access.
#[allow(clippy::too_many_arguments)]
pub async fn capture(
    config: &Path,
    origin: &str,
    kind: &str,
    after: &str,
    before: &str,
    expected: &str,
    destination: &Path,
    consent: bool,
    offline: bool,
) -> Result<()> {
    let ready = if !consent || offline {
        Err(eyre!("Remote capture requires --yes and online access"))
    } else {
        Context::read(config, origin, kind, after, before)
    };
    match ready {
        | Ok(context) if context.binding != expected => Err(eyre!("Source configuration or database changed; inspect sources again")),
        | Ok(context) => {
            let records = acorn::io::http::read_scope::capture(origin, 4 * 1024 * 1024, capture_records(&context, kind, after, before)).await;
            records
                .and_then(|records| {
                    now().map(|created| Plan {
                        binding: context.binding,
                        created,
                        records,
                        source: context.source,
                        version: 1,
                    })
                })
                .and_then(|plan| {
                    serde_json::to_vec(&plan).map_err(Into::into).map(|bytes| Envelope {
                        plan,
                        sha256: checksum(&bytes),
                    })
                })
                .and_then(|envelope| {
                    serde_json::to_vec(&envelope).map_err(Into::into).and_then(|bytes| {
                        let invalid_capture_bounds = bytes.len() as u64 > LIMIT
                            || envelope.plan.records.len() > 500
                            || envelope.plan.records.iter().map(|record| &record.id).collect::<BTreeSet<_>>().len() != envelope.plan.records.len();
                        if invalid_capture_bounds {
                            Err(eyre!("Capture exceeds its bounds or contains duplicate identities; nothing admitted"))
                        } else {
                            create(destination, &bytes).and_then(|()| output(&envelope.view()))
                        }
                    })
                })
        }
        | Err(why) => Err(why),
    }
}
async fn capture_records(context: &Context, kind: &str, after: &str, before: &str) -> Result<Vec<Candidate>> {
    if kind == "jsonl" {
        let configured_intake = context
            .document
            .power_automate()
            .and_then(|config| config.intake.as_ref().map(|inbox| (config, inbox)));
        match configured_intake {
            | None => Err(eyre!("JSONL source unavailable")),
            | Some((settings, inbox)) => match gitlab::jsonl::read_snapshot(inbox, &context.options).await {
                | Ok(snapshot) => reviewed::prepare_snapshot(&snapshot, settings, &context.document.registry(), &context.options)
                    .await
                    .and_then(|records| records.into_iter().map(|record| record.and_then(jsonl_candidate)).collect()),
                | Err(why) => Err(why),
            },
        }
    } else {
        let options = context.options.clone().with_params(vec![
            acorn::param!(KeyValuePair, "target_type", "note"),
            acorn::param!(KeyValuePair, "sort", "asc"),
            acorn::param!(KeyValuePair, "after", after),
            acorn::param!(KeyValuePair, "before", before),
        ]);
        service::events_bounded(&options, 500)
            .await
            .and_then(|events| events.into_iter().map(|event| note_candidate(event, context, after, before)).collect())
    }
}
fn create(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
        .open(path)
        .map_err(Into::into)
        .and_then(|mut file| file.write_all(bytes).and_then(|()| file.sync_all()).map_err(Into::into))
}
#[cfg(unix)]
fn database_identity(path: &Path) -> Result<Value> {
    use std::os::unix::fs::MetadataExt;
    fs::symlink_metadata(path).map_err(Into::into).and_then(|metadata| {
        if metadata.file_type().is_file() {
            Ok(json!([path, metadata.dev(), metadata.ino()]))
        } else {
            Err(eyre!("Select an existing regular operation database"))
        }
    })
}
#[cfg(not(unix))]
fn database_identity(_path: &Path) -> Result<Value> {
    Err(eyre!("Reviewed remote intake is not available on this platform"))
}
fn journal(path: &Path, value: &Value) -> Result<()> {
    let temporary = path.with_extension("pending");
    serde_json::to_vec(value)
        .map_err(Into::into)
        .and_then(|bytes| create(&temporary, &bytes))
        .and_then(|()| fs::rename(temporary, path).map_err(Into::into))
}
fn jsonl_candidate(record: IntakeRecord) -> Result<Candidate> {
    serde_json::to_value(&record).map_err(Into::into).map(|payload| Candidate {
        id: checksum(json!([record.source, record.commit, record.line, record.digest]).to_string().as_bytes()),
        label: format!(
            "Line {} · {}",
            record.line,
            record
                .operation_key
                .as_deref()
                .filter(|_| record.admission.is_some())
                .unwrap_or("invalid submission")
        ),
        disabled_reason: record
            .rejection
            .as_ref()
            .map(|_| "Submission validation failed; inspect the source line before capturing again".into()),
        kind: "jsonl".into(),
        evidence: json!({"source":record.source,"commit":record.commit,"line":record.line,"sha256":record.digest}),
        payload,
    })
}
fn note_candidate(event: gitlab::EventDetails, context: &Context, after: &str, before: &str) -> Result<Candidate> {
    let date = event.created_at.get(..10).filter(|date| date.parse::<jiff::civil::Date>().is_ok());
    if Some(event.project_id.to_string()).as_deref() != context.options.identifier() || !date.is_some_and(|date| date >= after && date <= before) {
        Err(eyre!("Captured note is outside the selected project or date window"))
    } else {
        intake::prepare_note(&event).and_then(|operation| {
            serde_json::to_value(&event).map_err(Into::into).map(|payload| Candidate {
                id: format!("note:{}", event.identifier),
                label: format!("Note {} · merge request {}", event.note.as_ref().map(|note| note.identifier).unwrap_or_default(), event.note.as_ref().and_then(|note| note.noteable_iid).unwrap_or_default()),
                disabled_reason: operation.is_none().then(|| "Unsupported note; no operation will be admitted".into()),
                kind: "notes".into(),
                evidence: json!({"event":event.identifier,"project":event.project_id,"created":event.created_at,"note":event.note.as_ref().map(|note|note.identifier),"merge_request":event.note.as_ref().and_then(|note|note.noteable_iid)}),
                payload,
            })
        })
    }
}
fn now() -> Result<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .map_err(Into::into)
}
fn output(value: &Value) -> Result<()> {
    serde_json::to_string_pretty(value).map_err(Into::into).map(|text| write_stdout(&text))
}
fn read(path: &Path, limit: u64) -> Result<String> {
    fs::symlink_metadata(path)
        .map_err(Into::into)
        .and_then(|metadata| {
            if metadata.file_type().is_file() && metadata.len() <= limit {
                File::open(path).map_err(Into::into)
            } else {
                Err(eyre!("Choose a bounded regular file"))
            }
        })
        .and_then(|file| {
            let mut text = String::new();
            file.take(limit.saturating_add(1))
                .read_to_string(&mut text)
                .map_err(Into::into)
                .and_then(|_| {
                    if text.len() as u64 <= limit {
                        Ok(text)
                    } else {
                        Err(eyre!("Capture file exceeds its size limit"))
                    }
                })
        })
}
/// Inspect the selected source and database identity without opening the queue or fetching data.
pub fn sources(config: &Path, origin: &str, kind: &str, after: &str, before: &str) -> Result<()> {
    Context::read(config, origin, kind, after, before).and_then(|context| output(&json!({"binding":context.binding,"source":context.source})))
}

#[cfg(test)]
mod tests;
