//! Bounded, opt-in netrc parsing for native credential selection.
use alloc::collections::BTreeMap;
use core::fmt;
use secrecy::{ExposeSecret, SecretString};
use thiserror::Error;

mod load;
pub use load::{load, NetrcSelection};

const MAX_BYTES: usize = 1024 * 1024;
const MAX_TOKENS: usize = 16_384;
/// A netrc parse failure that never includes credential contents.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum NetrcError {
    /// Credential loading was requested while network access is disabled.
    #[error("netrc credentials are unavailable in offline mode")]
    Offline,
    /// The selected home directory or credential file cannot be opened.
    #[error("selected netrc file is unavailable")]
    Unavailable,
    /// The selected file is not a protected regular file.
    #[error("selected netrc file must be a protected regular file")]
    InsecureFile,
    /// Credential file bytes are not UTF-8.
    #[error("selected netrc file is not UTF-8")]
    InvalidUtf8,
    /// The selected input exceeds the parser limit.
    #[error("netrc file exceeds the supported size")]
    TooLarge,
    /// A quoted or escaped token is incomplete.
    #[error("netrc file contains an incomplete token")]
    IncompleteToken,
    /// A record has an unsupported or incomplete shape.
    #[error("netrc file contains an invalid credential record")]
    InvalidRecord,
    /// Two machine records select the same normalized host.
    #[error("netrc file contains duplicate machine records")]
    DuplicateMachine,
}
/// One login and password pair with redacted diagnostics.
#[derive(Clone)]
pub struct Credentials {
    login: String,
    password: SecretString,
}
/// Parsed machine records with exact, case-insensitive hostname lookup.
#[derive(Clone, Default)]
pub struct Netrc(BTreeMap<String, Credentials>);
impl Credentials {
    /// Return the selected login for an authenticated request.
    pub fn login(&self) -> &str {
        &self.login
    }
    /// Return the selected password only to the request construction boundary.
    pub fn password(&self) -> &str {
        self.password.expose_secret()
    }
}
impl fmt::Debug for Credentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Credentials")
            .field("login", &"[redacted]")
            .field("password", &"[redacted]")
            .finish()
    }
}
impl fmt::Debug for Netrc {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Netrc")
            .field("machines", &self.0.keys().collect::<Vec<_>>())
            .finish()
    }
}
impl Netrc {
    /// Find one credential pair by exact hostname, ignoring default records.
    pub fn credentials(&self, host: &str) -> Option<&Credentials> {
        self.0.get(&host.to_ascii_lowercase())
    }
    /// Parse a restricted netrc dialect without reading files or making requests.
    pub fn parse(input: &str) -> Result<Self, NetrcError> {
        match input.len() <= MAX_BYTES {
            | true => tokenize(input).and_then(|tokens| Self::parse_records(&tokens)),
            | false => Err(NetrcError::TooLarge),
        }
    }
    fn parse_records(tokens: &[String]) -> Result<Self, NetrcError> {
        let mut machines = BTreeMap::new();
        let mut cursor = 0;
        let outcome = 'records: loop {
            if cursor >= tokens.len() {
                break 'records Ok(Netrc(machines));
            }
            let kind = tokens.get(cursor).map(String::as_str);
            let host = tokens.get(cursor.saturating_add(1)).map(String::as_str);
            let valid_header = match kind {
                | Some("default") => true,
                | Some("machine") => host.is_some_and(|value| !value.is_empty()),
                | _ => false,
            };
            if !valid_header {
                break 'records Err(NetrcError::InvalidRecord);
            }
            cursor = cursor.saturating_add(if kind == Some("default") { 1 } else { 2 });
            let mut login = None;
            let mut password = None;
            while tokens.get(cursor).is_some_and(|token| !matches!(token.as_str(), "machine" | "default")) {
                match (tokens.get(cursor).map(String::as_str), tokens.get(cursor.saturating_add(1))) {
                    | (Some("login"), Some(value)) => login = Some(value.clone()),
                    | (Some("password"), Some(value)) => password = Some(value.clone()),
                    | _ => break 'records Err(NetrcError::InvalidRecord),
                }
                cursor = cursor.saturating_add(2);
            }
            if kind == Some("machine") {
                let normalized = host.unwrap_or_default().to_ascii_lowercase();
                let valid_host = !normalized.contains(['/', ':', '@']) && !normalized.chars().any(char::is_whitespace);
                match (login, password, valid_host, machines.contains_key(&normalized)) {
                    | (Some(login), Some(password), true, false) if !login.is_empty() => {
                        machines.insert(
                            normalized,
                            Credentials {
                                login,
                                password: SecretString::new(password.into()),
                            },
                        );
                    }
                    | (Some(_), Some(_), true, true) => break 'records Err(NetrcError::DuplicateMachine),
                    | _ => break 'records Err(NetrcError::InvalidRecord),
                }
            }
        };
        outcome
    }
}
fn tokenize(input: &str) -> Result<Vec<String>, NetrcError> {
    let mut tokens = Vec::new();
    let mut in_macro = false;
    let outcome = 'lines: {
        let mut lines = input.lines();
        for line in &mut lines {
            if in_macro {
                in_macro = !line.trim().is_empty();
            } else {
                let mut chars = line.chars().peekable();
                let mut line_tokens = Vec::new();
                let mut inline_comment = false;
                while let Some(character) = chars.next() {
                    if character == '#' {
                        break;
                    }
                    if !character.is_whitespace() {
                        let mut token = String::new();
                        let mut quoted = false;
                        let mut escaped = false;
                        let mut current = Some(character);
                        while let Some(value) = current {
                            match (escaped, value) {
                                | (true, _) => {
                                    token.push(value);
                                    escaped = false;
                                }
                                | (false, '\\') => escaped = true,
                                | (false, '"') => quoted = !quoted,
                                | (false, '#') if !quoted => {
                                    inline_comment = true;
                                    break;
                                }
                                | (false, value) if value.is_whitespace() && !quoted => break,
                                | (false, value) => token.push(value),
                            }
                            current = chars.next();
                        }
                        if escaped || quoted {
                            break 'lines Err(NetrcError::IncompleteToken);
                        }
                        line_tokens.push(token);
                        if inline_comment {
                            break;
                        }
                    }
                }
                in_macro = line_tokens.first().is_some_and(|token| token == "macdef");
                if !in_macro {
                    tokens.extend(line_tokens);
                }
                if tokens.len() > MAX_TOKENS {
                    break 'lines Err(NetrcError::TooLarge);
                }
            }
        }
        Ok(tokens)
    };
    outcome
}
#[cfg(test)]
mod tests;
