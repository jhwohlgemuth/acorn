//! Review-bound persistent bot provisioning through the fixed companion and Docker workflow.
use super::super::{command, private_directory, verify};
use crate::fs::{read_text_bounded, TempDir};
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use core::time::Duration;
use data_encoding::{BASE64, HEXLOWER};
use ring::digest::{digest, SHA256};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};
use url::{Host, Url};

/// Exact-ID lifecycle authority for successfully created containers.
pub mod control;
mod target;

/// Existing CLI event delivery modes for a locally owned bot container.
#[derive(Clone, Copy, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EventSource {
    /// Receive webhooks and periodically poll for missed events.
    Hybrid,
    /// Periodically poll GitLab without registering an inbound receiver.
    #[default]
    Poll,
    /// Receive authenticated webhook events.
    Webhook,
}
/// Native-retained configuration snapshot and reviewed permanent destination.
pub struct Prepared {
    settings: Settings,
    source: PathBuf,
    content: String,
    destination: PathBuf,
    target: Option<target::Target>,
}
/// Closed deployment settings; configuration and destination come only from native pickers.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// Optional existing Docker context; configuration is staged on that target.
    #[serde(default)]
    pub context: Option<String>,
    /// Explicit delivery mode; existing requests remain polling-only.
    #[serde(default)]
    pub event_source: EventSource,
    /// Immutable, user-trusted ACORN container image reference.
    pub image: String,
    /// Unique Docker container name; also names its durable settings directory and state volume.
    pub name: String,
    /// Exact HTTPS GitLab origin.
    pub origin: String,
    /// Origin-scoped GitLab credential profile.
    pub profile: String,
    /// Observation credential profile at the fixed HTTP loopback origin.
    pub observation_profile: String,
    /// Optional private-network HTTPS observation origin; omitted for a local or forwarded listener.
    #[serde(default)]
    pub observation_origin: Option<String>,
    /// Explicit numeric GitLab project.
    pub project: u64,
    /// Local loopback observation port.
    pub port: u16,
    /// Poll interval in seconds.
    pub interval: u64,
    /// Receiver settings required only for webhook or hybrid delivery.
    #[serde(default)]
    pub webhook: Option<Webhook>,
}
/// Reviewed public receiver and protected inbound authentication profiles.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Webhook {
    /// Canonical HTTPS origin routed by the owner to the loopback listener.
    pub origin: String,
    /// Protected Endpoint profile for the legacy GitLab webhook token.
    pub profile: String,
    /// Whether startup may create or update the selected project's webhook.
    pub register: bool,
    /// Protected Endpoint profile for the Standard Webhooks signing secret.
    pub signing_profile: String,
}
impl EventSource {
    fn argument(self) -> &'static str {
        match self {
            | Self::Hybrid => "hybrid",
            | Self::Poll => "poll",
            | Self::Webhook => "webhook",
        }
    }
}
impl Prepared {
    /// Consume the exact reviewed authority and start the existing detached CLI bot workflow.
    pub fn apply(
        self,
        companion: &Path,
        expected_digest: &str,
        review: &str,
        consent: bool,
        credentials: (&str, &str, Option<(&str, &str)>),
        cancellation: CancellationToken,
    ) -> Result<Value, String> {
        let (gitlab_token, observation_token, webhook_tokens) = credentials;
        let permitted = if consent && review == self.review() && !cancellation.is_cancelled() {
            Ok(())
        } else {
            Err("Review and authorize this exact bot deployment".to_string())
        };
        permitted.and_then(|()|self.target.as_ref().map(|target|target.verify(cancellation.clone())).transpose().map(|_|())).and_then(|()|self.settings.validate()).and_then(|domain| {
            let valid=|secret: &str|!secret.is_empty() && secret.len()<=8192 && !secret.chars().any(char::is_control);
            let webhook_valid=self.settings.webhook.is_some()==webhook_tokens.is_some()&&webhook_tokens.is_none_or(|(token,signing)|valid(token)&&valid(signing)&&BASE64.decode(signing.strip_prefix("whsec_").unwrap_or(signing).as_bytes()).is_ok_and(|bytes|bytes.len()>=32)&&token!=signing&&token!=gitlab_token&&token!=observation_token&&signing!=gitlab_token&&signing!=observation_token);
            if valid(gitlab_token) && valid(observation_token) && gitlab_token!=observation_token && webhook_valid {Ok(domain)}else{Err("Use distinct nonempty GitLab, observation and selected webhook credentials; the signing secret must encode at least 32 bytes as base64".into())}
        }).and_then(|domain|read_source(&self.source).and_then(|current| {
            if current==self.content {Ok(domain)}else{Err("Configuration changed; select it and review again".into())}
        })).and_then(|domain|verify(companion,expected_digest,cancellation.clone()).map(|_|domain)).and_then(|domain| {
            TempDir::create("acorn-bot-setup").map_err(|_|"Cannot isolate bot setup".to_string()).and_then(|directory| {
                private_directory(directory.path()).and_then(|()|fs::write(directory.path().join(".env"),"").and_then(|()|fs::write(directory.path().join(".acorn.json"),"{}"))
                    .map_err(|_|"Cannot isolate bot configuration".to_string())).and_then(|()| {
                    if cancellation.is_cancelled(){Err("Bot setup cancelled before creating persistent resources".into())}
                    else {fs::create_dir(&self.destination).map_err(|_|"Cannot create a new bot directory; existing resources were preserved".to_string())}
                }).and_then(|()|private_directory(&self.destination)).and_then(|()| {
                    let config=self.destination.join("configuration.json");
                    fs::write(&config,&self.content).map_err(|_|"Cannot save the bot configuration; inspect its directory".to_string())
                        .and_then(|()|self.target.as_ref().map(|target|target.stage(&self.settings.image,&config,&checksum(self.content.as_bytes()),cancellation.clone())).transpose()).and_then(|configuration_volume| {
                        let base=command(companion,None);
                        let base=match std::env::var_os("SSH_AUTH_SOCK") {Some(socket) if self.target.is_some()=>base.env("SSH_AUTH_SOCK",socket),_=>base};
                        let base=match webhook_tokens {Some((token,signing))=>base.env("GITLAB_WEBHOOK_TOKEN",token).env("GITLAB_WEBHOOK_SIGNING_TOKEN",signing),None=>base};
                        let base=base.current_dir(directory.path())
                            .env("DOCKER_CONTEXT",self.settings.context.as_deref().unwrap_or("default")).env("ACORN_BOT_OBSERVATION_TOKEN",observation_token).env("GITLAB_TOKEN",gitlab_token)
                            .args(["--quiet","--no-local-database","--no-clear-cache","create","bot"]).arg(self.settings.project.to_string())
                            .args(["--runtime","docker","--detach","--event-source",self.settings.event_source.argument(),"--domain"]).arg(domain)
                            .arg("--name").arg(&self.settings.name).arg("--image").arg(&self.settings.image)
                            .arg("--bind").arg(format!("127.0.0.1:{}",self.settings.port))
                            .arg("--poll-interval").arg(self.settings.interval.to_string())
                            .arg("--volume").arg(format!("{}-state",self.settings.name)).arg("--config").arg(config);
                        let base=match (&self.target,&configuration_volume) { (Some(target),Some(volume))=>base.arg("--context").arg(&target.name).arg("--config-volume").arg(volume),_=>base};
                        let base=match &self.settings.webhook {Some(webhook)=>{let base=base.arg("--public-url").arg(&webhook.origin);if webhook.register {base.arg("--register-webhook")}else{base}},None=>base};
                        base.checked_execute(&ExecutionOptions::new().with_cancellation(cancellation).with_timeout(Duration::from_secs(300)).with_capture_limits(CaptureLimits::new(Some(64*1024),Some(2048))))
                            .map_err(|_|format!("Bot creation failed, timed out or was cancelled. Directory, container, state volume and configuration volume {:?} may remain on context {:?}; inspect Docker before retrying. Output is withheld to protect credentials.",configuration_volume,self.settings.context))
                            .map(|_|json!({"image":self.settings.image,"docker_target":self.target,"configuration_volume":configuration_volume,"configuration_sha256":checksum(self.content.as_bytes()),"status":"created","event_source":self.settings.event_source,"webhook":self.settings.webhook,"container":self.settings.name,"directory":self.destination,"volume":format!("{}-state",self.settings.name),"observation_origin":self.settings.observation_origin(),"profile":self.settings.observation_profile,"message":"Docker accepted bot creation. Check Bot status and Docker for readiness. The container persists after ACORN closes."}))
                    })
                })
            })
        })
    }
    /// Protected GitLab scope retained natively.
    pub fn gitlab_scope(&self) -> (&str, &str) {
        (&self.settings.origin, &self.settings.profile)
    }
    /// Protected observation scope retained natively.
    pub fn observation_scope(&self) -> (String, &str) {
        (self.settings.observation_origin(), &self.settings.observation_profile)
    }
    /// Inspect a native-selected JSON configuration and destination without contacting Docker or GitLab.
    pub fn preview(settings: Settings, source: &Path, parent: &Path) -> Result<Self, String> {
        settings
            .validate()
            .and_then(|_| read_source(source))
            .and_then(|content| {
                eserde::json::from_str::<Value>(&content)
                    .map_err(|_| "Select a valid JSON ACRE configuration (maximum 256 KiB)".to_string())
                    .and_then(|value| {
                        if value.is_object() {
                            Ok(content)
                        } else {
                            Err("ACRE configuration must be a JSON object".into())
                        }
                    })
            })
            .and_then(|content| {
                source
                    .canonicalize()
                    .and_then(|source| parent.canonicalize().map(|parent| (source, parent)))
                    .map_err(|_| "Selected source or parent folder is unavailable".to_string())
                    .and_then(|(source, parent)| {
                        let destination = parent.join(&settings.name);
                        let safe = destination
                            .to_str()
                            .is_some_and(|path| path.len() <= 4096 && !path.chars().any(|character| character.is_control() || character == ','));
                        if parent.is_dir() && !destination.exists() && safe {
                            settings
                                .context
                                .as_deref()
                                .map(|name| target::Target::inspect(name, CancellationToken::new()))
                                .transpose()
                                .map(|target| Self {
                                    settings,
                                    source,
                                    content,
                                    destination,
                                    target,
                                })
                        } else {
                            Err("Choose an existing parent folder without commas/control characters and a new bot directory name".into())
                        }
                    })
            })
    }
    /// Exact target and payload identity for one-use native consent.
    pub fn review(&self) -> String {
        checksum(
            json!([1, self.settings, self.source, self.content, self.destination, self.target])
                .to_string()
                .as_bytes(),
        )
    }
    /// Deployment summary and source content for review, containing no protected-store credential.
    pub fn view(&self) -> Value {
        json!({"review":self.review(),"settings":self.settings,"docker_target":self.target,"configuration":self.content,"configuration_sha256":checksum(self.content.as_bytes()),"source":self.source,"directory":self.destination,"volume":format!("{}-state",self.settings.name),"observation_origin":self.settings.observation_origin(),"effects":["Create a private permanent configuration directory","For a selected Docker context: stage and verify configuration in a unique target-side volume using a stopped helper; mount it read-only in the bot","Pull the exact image if missing and start a persistent Docker container","Pass GitLab and observation credentials to the container environment, visible to Docker administrators","Run the selected event mode and handlers allowed by the trusted configuration/image","Create or reuse the displayed named Docker volume for bot state"],"webhook":self.settings.webhook.as_ref().map(|webhook|json!({"receiver":format!("{}/webhooks/gitlab",webhook.origin),"registration":webhook.register,"effects":"Pass two separate inbound authentication secrets to Docker. Registration, if selected, may create or update the project webhook. An owner-managed HTTPS proxy must route /webhooks/gitlab to the loopback listener; ACORN does not configure DNS, TLS or a tunnel."})),"rollback":"The directory, container, project webhook or volume may remain after failure or cancellation. Inspect Docker and the displayed directory before retrying. No automatic rollback is performed."})
    }
    /// Receiver origin and the two protected inbound credential profiles, if selected.
    pub fn webhook_scope(&self) -> Option<(&str, &str, &str)> {
        self.settings
            .webhook
            .as_ref()
            .map(|webhook| (webhook.origin.as_str(), webhook.profile.as_str(), webhook.signing_profile.as_str()))
    }
}
impl Settings {
    /// Exact protected Endpoint scope for bot observation.
    pub fn observation_origin(&self) -> String {
        self.observation_origin
            .clone()
            .unwrap_or_else(|| format!("http://127.0.0.1:{}", self.port))
    }
    /// Refuse ambiguous image tags, invalid scopes and unsupported targets before any effects.
    pub fn validate(&self) -> Result<String, String> {
        let simple = |value: &str, limit: usize| {
            !value.is_empty()
                && value.len() <= limit
                && value.starts_with(|character: char| character.is_ascii_alphanumeric())
                && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        };
        let image = self.image.rsplit_once("@sha256:").is_some_and(|(name, hash)| {
            !name.is_empty()
                && name.contains('/')
                && name.len() <= 256
                && !name.starts_with('-')
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'/' | b'_' | b'-' | b':'))
                && hash.len() == 64
                && hash.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        });

        let invalid_observation_origin = self.observation_origin.as_ref().is_some_and(|origin| {
            Url::parse(origin).map_or(true, |url| {
                url.scheme() != "https" || url.host().is_none() || origin != &url.origin().ascii_serialization() || origin.len() > 512
            })
        });
        let invalid_webhook_selection =
            (self.event_source != EventSource::Poll) != self.webhook.is_some() || self.webhook.as_ref().is_some_and(|webhook| !webhook.validate());
        let invalid_bot_settings = !image
            || !simple(&self.name, 40)
            || !simple(&self.profile, 64)
            || !simple(&self.observation_profile, 64)
            || self.project == 0
            || self.port < 1024
            || !(10..=3600).contains(&self.interval);
        if !cfg!(any(target_os = "linux", target_os = "macos")) {
            Err("Bot setup supports macOS and Linux".into())
        } else if invalid_observation_origin {
            Err("Enter a canonical HTTPS observation origin or leave it blank for loopback/SSH forwarding".into())
        } else if invalid_webhook_selection {
            Err("Webhook/hybrid mode requires a canonical HTTPS receiver origin and distinct webhook/signing profiles; polling must omit receiver settings".into())
        } else if invalid_bot_settings {
            Err("Use an image pinned with @sha256:<64 lowercase hex digits>, simple name/profiles, positive project ID, port 1024–65535 and interval 10–3600 seconds".into())
        } else {
            Url::parse(&self.origin)
                .map_err(|_| "Enter a canonical HTTPS GitLab origin".to_string())
                .and_then(|url| {
                    let valid_gitlab_origin = url.scheme() == "https"
                        && matches!(url.host(), Some(Host::Domain(_)))
                        && self.origin == url.origin().ascii_serialization()
                        && self.origin.len() <= 512;
                    if valid_gitlab_origin {
                        Ok(self.origin.trim_start_matches("https://").to_string())
                    } else {
                        Err("Use only an HTTPS GitLab origin without credentials, paths, query or fragment".into())
                    }
                })
        }
    }
}
impl Webhook {
    fn validate(&self) -> bool {
        let profile = |value: &str| {
            !value.is_empty() && value.len() <= 64 && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        };
        profile(&self.profile)
            && profile(&self.signing_profile)
            && self.profile != self.signing_profile
            && self.origin.len() <= 512
            && Url::parse(&self.origin).is_ok_and(|url| {
                url.scheme() == "https" && matches!(url.host(), Some(Host::Domain(_))) && url.origin().ascii_serialization() == self.origin
            })
    }
}
fn checksum(bytes: &[u8]) -> String {
    HEXLOWER.encode(digest(&SHA256, bytes).as_ref())
}
fn read_source(path: &Path) -> Result<String, String> {
    fs::symlink_metadata(path)
        .map_err(|_| "Selected configuration unavailable".to_string())
        .and_then(|metadata| {
            if metadata.file_type().is_file() && metadata.len() <= 256 * 1024 {
                read_text_bounded(path, 256 * 1024).map_err(|_| "Select UTF-8 JSON configuration up to 256 KiB".into())
            } else {
                Err("Select a regular configuration file up to 256 KiB; symlinks are refused".into())
            }
        })
}

#[cfg(test)]
mod tests;
