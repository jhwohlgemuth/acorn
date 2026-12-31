//! Scoped secrets in the operating system's protected credential store.
use ring::{
    digest::{digest, SHA256},
    rand::{SecureRandom, SystemRandom},
};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use url::{Host, Url};

const SERVICE: &str = "org.ornl.acorn.desktop.credentials.v1";
const STORE_ERROR: &str = "Protected credential store unavailable, locked or access denied. Unlock it and restart ACORN if necessary.";
pub(crate) trait Store {
    fn delete(&self, handle: &str) -> Result<(), String>;
    fn load(&self, handle: &str) -> Result<Option<SecretString>, String>;
    fn save(&self, handle: &str, secret: &SecretString) -> Result<(), String>;
}
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Kind {
    Callback,
    Claude,
    Codex,
    Copilot,
    Daemon,
    Endpoint,
    Github,
    Gitlab,
    Opencode,
}
pub(crate) struct NativeStore;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SaveRequest {
    pub consent: bool,
    pub scope: Scope,
    pub secret: SecretString,
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Scope {
    pub kind: Kind,
    pub origin: String,
    pub profile: String,
}
#[derive(Debug, Serialize)]
pub(crate) struct Status {
    pub handle: String,
    pub scope: Scope,
    pub stored: bool,
}
impl Store for NativeStore {
    fn delete(&self, handle: &str) -> Result<(), String> {
        entry(handle).and_then(|entry| match entry.delete_credential() {
            | Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            | Err(_) => Err(STORE_ERROR.into()),
        })
    }
    fn load(&self, handle: &str) -> Result<Option<SecretString>, String> {
        entry(handle).and_then(|entry| match entry.get_password() {
            | Ok(secret) => Ok(Some(secret.into())),
            | Err(keyring::Error::NoEntry) => Ok(None),
            | Err(_) => Err(STORE_ERROR.into()),
        })
    }
    fn save(&self, handle: &str, secret: &SecretString) -> Result<(), String> {
        entry(handle).and_then(|entry| entry.set_password(secret.expose_secret()).map_err(|_| STORE_ERROR.into()))
    }
}
impl SaveRequest {
    pub(crate) fn validate(&self) -> Result<(), String> {
        let secret = self.secret.expose_secret();
        if !self.consent {
            Err("Consent is required to save or replace this scoped credential".into())
        } else if secret.is_empty() || secret.len() > 8192 || secret.chars().any(char::is_control) {
            Err("Enter a credential of 1–8192 bytes without control characters".into())
        } else {
            self.scope.normalized().and_then(|scope| {
                if scope.kind == Kind::Callback {
                    acorn_host::command::intake::delivery::validate_url(secret, &scope.origin)
                } else {
                    Ok(())
                }
            })
        }
    }
}
impl Scope {
    fn handle(&self) -> Result<String, String> {
        serde_json::to_vec(self)
            .map(|bytes| digest(&SHA256, &bytes).as_ref().iter().map(|byte| format!("{byte:02x}")).collect())
            .map_err(|_| "Cannot identify credential scope".into())
    }
    pub(crate) fn normalized(&self) -> Result<Self, String> {
        let invalid_credential_scope = self.profile.is_empty()
            || self.profile.len() > 64
            || !self
                .profile
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
            || self.origin.len() > 512;
        if invalid_credential_scope {
            Err("Use a profile identifier of 1–64 letters, digits, hyphens or underscores and an origin of at most 512 bytes".into())
        } else {
            Url::parse(&self.origin)
                .map_err(|_| "Enter an HTTPS origin, such as https://github.com".to_string())
                .and_then(|url| {
                    let loopback = match url.host() {
                        | Some(Host::Ipv4(address)) => address.is_loopback(),
                        | Some(Host::Ipv6(address)) => address.is_loopback(),
                        | Some(Host::Domain(name)) => name == "localhost",
                        | None => false,
                    };
                    let local_service = !matches!(self.kind, Kind::Callback | Kind::Github | Kind::Gitlab) && url.scheme() == "http" && loopback;

                    let invalid_credential_origin = url.host_str().is_none()
                        || !(url.scheme() == "https" || local_service)
                        || !url.username().is_empty()
                        || url.password().is_some()
                        || url.path() != "/"
                        || url.query().is_some()
                        || url.fragment().is_some();
                    if invalid_credential_origin {
                        Err("Use an HTTPS origin without paths, credentials, query or fragment; service profiles also allow loopback HTTP".into())
                    } else {
                        Ok(Self {
                            kind: self.kind,
                            origin: url.origin().ascii_serialization(),
                            profile: self.profile.clone(),
                        })
                    }
                })
        }
    }
}
pub(crate) fn delete(store: &impl Store, scope: Scope) -> Result<Status, String> {
    scope.normalized().and_then(|scope| {
        scope.handle().and_then(|handle| {
            store.delete(&handle).map(|()| Status {
                handle,
                scope,
                stored: false,
            })
        })
    })
}
fn entry(handle: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICE, handle).map_err(|_| STORE_ERROR.into())
}
pub(crate) fn generate(store: &impl Store, scope: Scope, consent: bool) -> Result<Status, String> {
    if !consent {
        Err("Authorize creation for the displayed service origin and profile".into())
    } else if !matches!(scope.kind, Kind::Daemon | Kind::Endpoint) {
        Err("Generate secrets only for service Endpoint or Daemon profiles; provider tokens must come from their issuer".into())
    } else {
        scope.normalized().and_then(|scope| {
            scope.handle().and_then(|handle| {
                store.load(&handle).and_then(|existing| {
                    if existing.is_some() {
                        Err("A credential already exists for this scope. Choose a new profile to preserve it.".into())
                    } else {
                        let mut bytes = [0u8; 32];
                        SystemRandom::new()
                            .fill(&mut bytes)
                            .map_err(|_| "Operating-system secret generation failed".to_string())
                            .and_then(|()| {
                                let secret = SecretString::from(bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>());
                                store.save(&handle, &secret).map(|()| Status { handle, scope, stored: true })
                            })
                    }
                })
            })
        })
    }
}
pub(crate) fn load(store: &impl Store, scope: Scope) -> Result<SecretString, String> {
    scope.normalized().and_then(|scope| scope.handle()).and_then(|handle| {
        store
            .load(&handle)
            .and_then(|secret| secret.ok_or_else(|| "No saved credential matches this origin and profile".into()))
    })
}
pub(crate) fn save(store: &impl Store, request: SaveRequest) -> Result<Status, String> {
    request.validate().and_then(|()| request.scope.normalized()).and_then(|scope| {
        scope
            .handle()
            .and_then(|handle| store.save(&handle, &request.secret).map(|()| Status { handle, scope, stored: true }))
    })
}
pub(crate) fn status(store: &impl Store, scope: Scope) -> Result<Status, String> {
    scope.normalized().and_then(|scope| {
        scope.handle().and_then(|handle| {
            store.load(&handle).map(|secret| Status {
                handle,
                scope,
                stored: secret.is_some(),
            })
        })
    })
}

#[cfg(test)]
mod tests;
