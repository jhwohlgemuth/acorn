//! Windows Service Control Manager registration for the selected user.
//!
//! `acornd install` runs as the user the service will run as. That process checks the configuration and the protected
//! token, then runs one elevated Windows PowerShell script through UAC. The script refuses any `acornd` service that
//! ACORN does not manage. It asks for the account's password with `Get-Credential` and passes the credential straight
//! to `New-Service`, so the password never enters arguments, configuration or logs. When the account lacks the
//! `SeServiceLogonRight` user right, the script grants it with `secedit /configure`, keeping every existing holder, and
//! records the grant in the service's registry key; uninstall, or a failed install, revokes only a grant it recorded.
//! The registered service starts automatically, restarts after failures, and lets the selected user start, stop and query it without elevation.
//!
//! Installing over a managed service that already runs as the selected user only changes its binary and configuration
//! paths, so an upgrade or rollback keeps the stored credential and asks for no password.
//! When Windows no longer accepts that credential, the script falls back to the full registration.
//!
//! An SSH session can show neither the UAC prompt nor the credential prompt. There the script runs directly and only
//! when the session already has administrator rights, so SSH can update, roll back and remove a service but the first
//! registration has to happen on the desktop.
use crate::config::DaemonConfig;
use crate::install::TargetPaths;
use crate::protection::windows::{open_owner_only, protect_directory, system_binary, windows_powershell};
use crate::util::constants::protection::{POWERSHELL, WHOAMI};
use crate::util::constants::service::{
    DESCRIPTION, DISPLAY_NAME, ELEVATED_LEVELS, EXIT_CREDENTIAL_CANCELLED, EXIT_DELETE_PENDING, EXIT_FAILED, EXIT_NEEDS_DESKTOP, EXIT_NO_LOGON_RIGHT,
    EXIT_START_FAILED, EXIT_UNMANAGED, GRANTED_LOGON_RIGHT, LOGON_RIGHT_TEMPLATE, MANAGED_MARKER, SC, SC_SERVICE_MISSING, SECEDIT,
    SELECTED_USER_RIGHTS, SERVICE_DACL, SERVICE_KEY, SERVICE_NAME, SERVICE_SACL, SSH_SESSION,
};
use acorn_cmd::{args, cmd};
use assets::ServiceScript;
use data_encoding::BASE64;
use std::env;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use tracing::info;

mod assets;

/// Run a script elevated and return its exit code.
type Elevate = fn(&str) -> io::Result<i32>;
/// Closed lifecycle actions for the registered service that need no elevation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServiceAction {
    /// Restart the registered service.
    Restart,
    /// Start the registered service.
    Start,
    /// Stop the registered service.
    Stop,
}
/// Validated inputs for registering the service.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Registration {
    /// Account the service runs as.
    pub(crate) account: ServiceAccount,
    /// Absolute path of the running `acornd.exe`.
    pub(crate) binary: PathBuf,
    /// Absolute path of the validated configuration.
    pub(crate) config: PathBuf,
}
/// Windows account that registers and runs the service.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct ServiceAccount {
    /// Security identifiers of the account's groups.
    pub(crate) groups: Vec<String>,
    /// Account name as `DOMAIN\user`.
    pub(crate) name: String,
    /// Account security identifier.
    pub(crate) sid: String,
}
impl Registration {
    /// `ImagePath` of the service: the quoted binary, the `service` subcommand and the quoted configuration.
    pub(crate) fn binary_path_name(&self) -> io::Result<String> {
        service_path(&self.binary).and_then(|binary| service_path(&self.config).map(|config| format!("\"{binary}\" service \"{config}\"")))
    }
    /// Elevated script that checks the logon right, repoints or replaces only a managed service, registers, protects and starts it.
    ///
    /// Windows restarts a crashed service on its own, perhaps from the earlier paths while the script changes them.
    /// A service that already runs when the script starts it is therefore stopped and started again.
    pub(crate) fn install_script(&self) -> io::Result<String> {
        self.binary_path_name().map(|binary_path_name| {
            let sids = self.account.sid_list();
            let account = literal(&self.account.name);
            let path = literal(&binary_path_name);
            let descriptor = literal(&self.security_descriptor());
            let user_sid = literal(&self.account.sid);
            let install = ServiceScript::Install.call(&format!(
                "-Account {account} -UserSid {user_sid} -BinPath {path} -Sddl {descriptor} -Sids (({sids}) -split ',')"
            ));
            format!("{}\n{install}", prelude())
        })
    }
    /// Service security descriptor: the default entries plus start, stop and query access for the selected user.
    pub(crate) fn security_descriptor(&self) -> String {
        format!("{SERVICE_DACL}(A;;{SELECTED_USER_RIGHTS};;;{}){SERVICE_SACL}", self.account.sid)
    }
}
impl ServiceAccount {
    /// Read the current account and its groups with `whoami`.
    fn current() -> io::Result<Self> {
        system_binary(env::var_os("SystemRoot"), WHOAMI).and_then(|binary| {
            let user = cmd!(binary.clone(), args!["/user", "/fo", "csv", "/nh"]);
            let groups = cmd!(binary, args!["/groups", "/fo", "csv", "/nh"]);
            user.and_then(|user| {
                groups.and_then(|groups| {
                    let succeeded = user.status.success() && groups.status.success();
                    let account = succeeded
                        .then(|| Self::parse(&String::from_utf8_lossy(&user.stdout), &String::from_utf8_lossy(&groups.stdout)))
                        .flatten();
                    account.ok_or_else(|| io::Error::other("Cannot determine the current Windows account with whoami"))
                })
            })
        })
    }
    /// Run `script` in this session without any prompt, refusing an account whose process has no administrator rights.
    ///
    /// No window shows a failure here, so the script's own message becomes the error.
    pub(crate) fn elevate_in_session(&self, script: &str) -> io::Result<i32> {
        if self.is_elevated() {
            windows_powershell(args!["-NoLogo", "-NoProfile", "-NonInteractive", "-EncodedCommand", encoded(script)]).and_then(|output| {
                let code = output.status.code().unwrap_or(EXIT_FAILED);
                let stdout = String::from_utf8_lossy(&output.stdout);
                let message = stdout.split_whitespace().collect::<Vec<_>>().join(" ");
                if message.is_empty() || matches!(code, 0 | EXIT_NEEDS_DESKTOP) {
                    Ok(code)
                } else {
                    Err(io::Error::other(message))
                }
            })
        } else {
            let message = "This SSH session has no administrator rights; connect as a member of Administrators";
            Err(io::Error::new(ErrorKind::PermissionDenied, message))
        }
    }
    /// Whether the process that listed these groups already runs with administrator rights.
    pub(crate) fn is_elevated(&self) -> bool {
        self.groups.iter().any(|group| ELEVATED_LEVELS.contains(&group.as_str()))
    }
    /// Parse `whoami /user /fo csv /nh` and `whoami /groups /fo csv /nh` output.
    pub(crate) fn parse(user: &str, groups: &str) -> Option<Self> {
        let fields = |line: &str| line.trim().trim_matches('"').split("\",\"").map(str::to_string).collect::<Vec<_>>();
        let is_sid = |value: &String| {
            let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
            value.strip_prefix("S-1-").is_some_and(|rest| rest.split('-').all(digits))
        };
        let user = user.lines().find(|line| !line.trim().is_empty()).map(fields);
        let groups = groups
            .lines()
            .filter(|line| !line.trim().is_empty())
            .filter_map(|line| fields(line).get(2).cloned())
            .filter(is_sid)
            .collect::<Vec<_>>();
        let is_name = |value: &String| !value.is_empty() && !value.contains(char::is_control);
        user.and_then(|fields| match fields.as_slice() {
            | [name, sid] if is_name(name) && is_sid(sid) => {
                let account = Self {
                    groups,
                    name: name.clone(),
                    sid: sid.clone(),
                };
                Some(account)
            }
            | _ => None,
        })
    }
    /// PowerShell expression for the comma-separated SIDs that can hold the logon right: the account and its groups.
    ///
    /// The list has to fit an encoded command line, so SIDs of the account's own domain are shortened to `~RID`, and
    /// integrity levels and logon sessions, which cannot hold a user right, are left out.
    fn sid_list(&self) -> String {
        let domain = self.sid.rsplit_once('-').map_or("", |(domain, _)| domain);
        let sids = core::iter::once(&self.sid)
            .chain(&self.groups)
            .filter(|sid| !sid.starts_with("S-1-16-") && !sid.starts_with("S-1-5-5-"))
            .map(|sid| match sid.rsplit_once('-') {
                | Some((prefix, rid)) if prefix == domain => format!("~{rid}"),
                | _ => sid.clone(),
            })
            .collect::<Vec<_>>()
            .join(",");
        format!("'{sids}' -replace '~','{domain}-'")
    }
    /// This account with its name looked up as Unicode text, since `whoami` writes piped names in the OEM code page.
    pub(crate) fn with_unicode_name(self) -> Self {
        let lookup = ServiceScript::AccountName.call(&format!("-Sid '{}'", self.sid));
        let name = query_text(&lookup).ok().flatten().filter(|name| !name.starts_with('\\'));
        Self {
            name: name.unwrap_or_else(|| self.name.clone()),
            ..self
        }
    }
}
impl ServiceAction {
    /// PowerShell cmdlet that performs the action and waits for it to finish.
    const fn cmdlet(self) -> &'static str {
        match self {
            | Self::Restart => "Restart-Service",
            | Self::Start => "Start-Service",
            | Self::Stop => "Stop-Service",
        }
    }
    /// Run the action on the registered service as the selected user, without elevation.
    ///
    /// # Errors
    ///
    /// Returns the Service Control Manager's error, for example when the service is not installed or the user lacks access.
    pub fn run(self) -> io::Result<()> {
        let script = ServiceScript::Control.call(&format!("-Cmdlet {} -Name {SERVICE_NAME}", self.cmdlet()));
        powershell(&script).and_then(|output| {
            let message = || first_line(&output.stderr).unwrap_or_else(|| format!("{} failed", self.cmdlet()));
            output.status.success().then_some(()).ok_or_else(|| io::Error::other(message()))
        })
    }
}
/// Executable of a service command line, quoted or not.
pub(crate) fn configured_binary(command: &str) -> Option<PathBuf> {
    let command = command.trim();
    match command.strip_prefix('"') {
        | Some(quoted) => quoted.split('"').next(),
        | None => command.split_whitespace().next(),
    }
    .filter(|path| !path.is_empty())
    .map(PathBuf::from)
}
/// Run `script` with administrator rights: directly in an SSH session that already has them, otherwise through UAC.
fn elevate(script: &str) -> io::Result<i32> {
    match is_ssh_session() {
        | true => ServiceAccount::current().and_then(|account| account.elevate_in_session(script)),
        | false => elevate_with_prompt(script),
    }
}
/// Run `script` through UAC in an elevated Windows PowerShell and return its exit code.
///
/// The script travels as `-EncodedCommand`, never through a file another process could change before it runs.
fn elevate_with_prompt(script: &str) -> io::Result<i32> {
    system_binary(env::var_os("SystemRoot"), POWERSHELL).and_then(|binary| {
        powershell(&launcher(script, &binary)).and_then(|output| {
            let refused = || {
                let reason = first_line(&output.stderr);
                let message = reason.unwrap_or_else(|| "Administrator approval was not granted, or the elevated script did not run".to_string());
                io::Error::new(ErrorKind::PermissionDenied, message)
            };
            match output.status.code() {
                | Some(code) if code != 1 => Ok(code),
                | _ => Err(refused()),
            }
        })
    })
}
/// Map an elevated script's exit code to the result of `action`.
pub(crate) fn elevated_outcome(code: i32, action: &str) -> io::Result<()> {
    let no_logon_right = "Windows did not keep the 'Log on as a service' right that install granted; Group Policy may manage it on this computer";
    let cancelled = "The credential prompt was cancelled; a service whose stored password Windows rejected stays stopped";
    let unmanaged = format!("Refusing to {action} a Windows service named {SERVICE_NAME} that ACORN does not manage");
    let pending = format!("The earlier {SERVICE_NAME} service is still marked for deletion; close Services and Event Viewer, then retry");
    let failed = format!("Windows service {action} failed; the elevated window showed the cause");
    let needs_desktop = format!(
        "Install {SERVICE_NAME} from a desktop session on that computer: its first install, and any after the account's credential changed, \
         cannot run over SSH. A service whose stored credential Windows rejected stays stopped until then"
    );
    let not_started = format!(
        "{SERVICE_NAME} was registered but did not start. A logon failure means Windows rejected the password: for an account linked to a \
         Microsoft account, use that account's password, not a PIN, and turn off Windows Hello-only sign-in if it is on. Run acornd install \
         again to replace the registration, or acornd uninstall to remove it"
    );
    let failure = match code {
        | 0 => None,
        | EXIT_NO_LOGON_RIGHT => Some((ErrorKind::PermissionDenied, no_logon_right.to_string())),
        | EXIT_UNMANAGED => Some((ErrorKind::AlreadyExists, unmanaged)),
        | EXIT_CREDENTIAL_CANCELLED => Some((ErrorKind::Interrupted, cancelled.to_string())),
        | EXIT_DELETE_PENDING => Some((ErrorKind::Other, pending)),
        | EXIT_FAILED => Some((ErrorKind::Other, failed)),
        | EXIT_NEEDS_DESKTOP => Some((ErrorKind::PermissionDenied, needs_desktop)),
        | EXIT_START_FAILED => Some((ErrorKind::Other, not_started)),
        | other => Some((ErrorKind::Other, format!("Windows service {action} exited with code {other}"))),
    };
    failure.map_or(Ok(()), |(kind, message)| Err(io::Error::new(kind, message)))
}
/// `script` as the Base64 UTF-16 text that `-EncodedCommand` takes.
fn encoded(script: &str) -> String {
    BASE64.encode(&script.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>())
}
/// First nonempty line of command output.
fn first_line(bytes: &[u8]) -> Option<String> {
    String::from_utf8_lossy(bytes)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}
/// Install or replace the selected user's service and start it; the public entry point over [`install_with`].
///
/// # Errors
///
/// Returns an error when the configuration, token or account check fails, when administrator approval is refused, or
/// when the elevated registration fails.
pub fn install(config: &Path) -> io::Result<()> {
    install_with(config, elevate)
}
/// [`install`] with a replaceable elevation step, so tests can stand in for UAC and the Service Control Manager.
pub(crate) fn install_with(config: &Path, elevate: Elevate) -> io::Result<()> {
    preflight_token()
        .and_then(|()| fs::canonicalize(config))
        .map(|config| strip_verbatim(&config))
        .and_then(|config| {
            DaemonConfig::load(&config)
                .map_err(|error| io::Error::other(format!("Invalid daemon configuration: {error}")))
                .map(|_| config)
        })
        .and_then(|config| {
            env::current_exe()
                .and_then(fs::canonicalize)
                .map(|binary| strip_verbatim(&binary))
                .and_then(|binary| {
                    ServiceAccount::current().map(|account| Registration {
                        account: account.with_unicode_name(),
                        binary,
                        config,
                    })
                })
        })
        .and_then(|registration| registration.install_script())
        .and_then(|script| elevate(&script))
        .and_then(|code| elevated_outcome(code, "install"))
        .map(|()| info!(service = SERVICE_NAME, "Windows service installed and started"))
}
/// Whether the Service Control Manager knows a service named [`SERVICE_NAME`].
fn installed() -> io::Result<bool> {
    system_binary(env::var_os("SystemRoot"), SC)
        .and_then(|binary| cmd!(binary, args!["query", SERVICE_NAME]))
        .map(|output| output.status.code() != Some(SC_SERVICE_MISSING))
}
/// Whether this process runs in an SSH session, which can show neither the UAC prompt nor the credential prompt.
pub fn is_ssh_session() -> bool {
    env::var_os(SSH_SESSION).is_some()
}
/// Unelevated PowerShell command that runs `script` through UAC with the Windows PowerShell at `binary` and exits with its code.
pub(crate) fn launcher(script: &str, binary: &str) -> String {
    ServiceScript::Elevate.call(&format!("-PowerShell {} -Encoded '{}'", literal(binary), encoded(script)))
}
/// PowerShell expression that rebuilds `text` from character codes, so no character in it needs quoting.
pub(crate) fn literal(text: &str) -> String {
    let codes = text.encode_utf16().map(|code| code.to_string()).collect::<Vec<_>>().join(",");
    format!("(-join [char[]]@({codes}))")
}
/// Run a Windows PowerShell command without elevation and capture its output.
fn powershell(script: &str) -> io::Result<std::process::Output> {
    windows_powershell(args!["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", script])
}
/// Require the selected user's protected daemon token before registering a service that reads it.
fn preflight_token() -> io::Result<()> {
    TargetPaths::resolve()
        .map_err(|error| io::Error::other(error.to_string()))
        .and_then(|paths| open_owner_only(&paths.data().join("token")))
        .map(|_| ())
}
/// Shared start of every elevated script: names, exit codes, system binaries and the functions both scripts use.
fn prelude() -> String {
    let exits = format!(
        "@{{ CredentialCancelled = {EXIT_CREDENTIAL_CANCELLED}; DeletePending = {EXIT_DELETE_PENDING}; Failed = {EXIT_FAILED}; \
         NeedsDesktop = {EXIT_NEEDS_DESKTOP}; NoLogonRight = {EXIT_NO_LOGON_RIGHT}; StartFailed = {EXIT_START_FAILED}; Unmanaged = {EXIT_UNMANAGED} }}"
    );
    let parameters = [
        ("Name", literal(SERVICE_NAME)),
        ("Display", literal(DISPLAY_NAME)),
        ("Description", literal(DESCRIPTION)),
        ("Marker", literal(MANAGED_MARKER)),
        ("Key", literal(SERVICE_KEY)),
        ("GrantValue", literal(GRANTED_LOGON_RIGHT)),
        ("Header", literal(LOGON_RIGHT_TEMPLATE)),
        ("ServiceControl", literal(SC)),
        ("SecurityEditor", literal(SECEDIT)),
        ("Exits", exits),
    ];
    let parameters = parameters.map(|(name, value)| format!("-{name} {value}")).join(" ");
    ServiceScript::Prelude.define(&parameters)
}
/// Create `directory` when missing and restrict it to the current user, SYSTEM and Administrators.
///
/// New children inherit the restriction, which is the Windows counterpart of a mode `0700` directory.
pub fn prepare_private_dir(directory: &Path) -> io::Result<()> {
    fs::create_dir_all(directory).and_then(|()| protect_directory(directory))
}
/// Text that a PowerShell `query` returns, or `None` when it is empty.
///
/// The text travels as UTF-16 code units, because Windows console tools and PowerShell write piped text in the OEM code
/// page, which loses characters of other languages.
pub(crate) fn query_text(query: &str) -> io::Result<Option<String>> {
    let script = ServiceScript::QueryText.call(&format!("-Query {{ {query} }}"));
    powershell(&script).and_then(|output| {
        let codes = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let units = codes.split(',').map(str::parse::<u16>).collect::<Result<Vec<_>, _>>();
        let text = units.ok().and_then(|units| String::from_utf16(&units).ok());
        let failed = || io::Error::other(first_line(&output.stderr).unwrap_or_else(|| "Windows PowerShell returned no text".to_string()));
        match (output.status.success(), codes.is_empty()) {
            | (true, true) => Ok(None),
            | (true, false) => text.map(Some).ok_or_else(failed),
            | (false, _) => Err(failed()),
        }
    })
}
/// Executable the registered service runs, or `None` when no service named `acornd` exists.
///
/// The path comes from the registry rather than `sc.exe qc`, whose field names are translated in some Windows languages.
pub fn registered_binary() -> io::Result<Option<PathBuf>> {
    installed().and_then(|present| match present {
        | true => {
            let query = ServiceScript::Command.call(&format!("-Key {}", literal(SERVICE_KEY)));
            query_text(&query).and_then(|command| {
                let binary = command.as_deref().and_then(configured_binary);
                binary
                    .map(Some)
                    .ok_or_else(|| io::Error::other("The Windows service registration names no executable"))
            })
        }
        | false => Ok(None),
    })
}
/// Path text for a service command line: absolute, Unicode, with no quotes or control characters.
pub(crate) fn service_path(path: &Path) -> io::Result<String> {
    path.to_str()
        .filter(|text| path.is_absolute() && !text.contains('"') && !text.chars().any(char::is_control))
        .map(str::to_string)
        .ok_or_else(|| {
            io::Error::new(
                ErrorKind::InvalidInput,
                format!("Service path must be absolute Unicode text without quotes: {}", path.display()),
            )
        })
}
/// Log the registered service's Service Control Manager status.
///
/// # Errors
///
/// Returns an error when the service is not installed or cannot be queried.
pub fn status() -> io::Result<()> {
    system_binary(env::var_os("SystemRoot"), SC)
        .and_then(|binary| cmd!(binary, args!["query", SERVICE_NAME]))
        .and_then(|output| {
            let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let missing = || io::Error::new(ErrorKind::NotFound, format!("Windows service {SERVICE_NAME} is not installed"));
            let failed = || io::Error::other(first_line(&output.stdout).unwrap_or_else(|| "sc.exe query failed".to_string()));
            match output.status.code() {
                | Some(0) => {
                    info!(service = SERVICE_NAME, status = %text, "Windows service status");
                    Ok(())
                }
                | Some(SC_SERVICE_MISSING) => Err(missing()),
                | _ => Err(failed()),
            }
        })
}
/// Drop the `\\?\` prefix that `fs::canonicalize` adds to drive paths, which services and users do not expect.
pub(crate) fn strip_verbatim(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    let stripped = text.strip_prefix(r"\\?\").filter(|rest| rest.as_bytes().get(1) == Some(&b':'));
    stripped.map_or_else(|| path.to_path_buf(), PathBuf::from)
}
/// Stop and remove only an ACORN-managed service, succeeding when none is installed; the public entry point over [`uninstall_with`].
///
/// # Errors
///
/// Returns an error when administrator approval is refused, the service is not managed by ACORN, or removal fails.
pub fn uninstall() -> io::Result<()> {
    uninstall_with(installed, elevate)
}
/// Elevated script that removes the service only when ACORN manages it.
pub(crate) fn uninstall_script() -> String {
    format!("{}\n{}", prelude(), ServiceScript::Uninstall.call(""))
}
/// [`uninstall`] with replaceable presence and elevation steps.
pub(crate) fn uninstall_with(installed: fn() -> io::Result<bool>, elevate: Elevate) -> io::Result<()> {
    installed().and_then(|present| match present {
        | true => {
            let removed = elevate(&uninstall_script()).and_then(|code| elevated_outcome(code, "uninstall"));
            removed.map(|()| info!(service = SERVICE_NAME, "Windows service removed"))
        }
        | false => {
            info!(service = SERVICE_NAME, "Windows service is not installed");
            Ok(())
        }
    })
}

#[cfg(test)]
mod tests;
