//! Windows Service Control Manager registration for the selected user.
//!
//! `acornd install` runs as the user the service will run as. That process checks the configuration and the protected
//! token, then runs one elevated Windows PowerShell script through UAC. The script refuses any `acornd` service that
//! ACORN does not manage. It asks for the account's password with `Get-Credential` and passes the credential straight
//! to `New-Service`, so the password never enters arguments, configuration or logs. When the account lacks the
//! `SeServiceLogonRight` user right, the script grants it with `secedit /configure`, keeping every existing holder, and
//! records the grant in the service's registry key; uninstall, or a failed install, revokes only a grant it recorded.
//! The registered service starts automatically, restarts after failures, and lets the selected user start, stop and
//! query it without elevation.
use crate::config::DaemonConfig;
use crate::install::TargetPaths;
use crate::protection::windows::{open_owner_only, system_binary, windows_powershell};
use crate::util::constants::protection::{POWERSHELL, WHOAMI};
use crate::util::constants::service::{
    DESCRIPTION, DISPLAY_NAME, EXIT_CREDENTIAL_CANCELLED, EXIT_DELETE_PENDING, EXIT_FAILED, EXIT_NO_LOGON_RIGHT, EXIT_START_FAILED, EXIT_UNMANAGED,
    GRANTED_LOGON_RIGHT, LOGON_RIGHT_TEMPLATE, MANAGED_MARKER, SC, SC_SERVICE_MISSING, SECEDIT, SELECTED_USER_RIGHTS, SERVICE_DACL, SERVICE_KEY,
    SERVICE_NAME, SERVICE_SACL,
};
use acorn_cmd::{args, cmd};
use data_encoding::BASE64;
use std::env;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use tracing::info;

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
    /// Elevated script that checks the logon right, replaces only a managed service, registers, protects and starts it.
    pub(crate) fn install_script(&self) -> io::Result<String> {
        self.binary_path_name().map(|binary_path_name| {
            let sids = core::iter::once(&self.account.sid)
                .chain(&self.account.groups)
                .map(|sid| literal(sid))
                .collect::<Vec<_>>()
                .join(",");
            let account = literal(&self.account.name);
            let path = literal(&binary_path_name);
            let descriptor = literal(&self.security_descriptor());
            let user_sid = literal(&self.account.sid);
            let wait_for_removal = "foreach ($i in 1..40) { if (-not (Get-CimInstance -ClassName Win32_Service -Filter \"Name='$name'\")) { break }; Start-Sleep -Milliseconds 250 }";
            format!(
                "{prelude}\
                 $account = {account}; $userSid = {user_sid}; $binPath = {path}; $sddl = {descriptor}; $sids = @({sids}); \
                 $rights = @(Get-LogonRight); \
                 $short = ($account -split '\\\\')[-1]; \
                 $forms = @($userSid, $account, $short); \
                 $holding = Get-Holders $rights (@($sids) + $account + $short); \
                 $existing = Get-CimInstance -ClassName Win32_Service -Filter \"Name='$name'\"; \
                 if ($existing -and -not (Test-Managed $existing)) {{ Fail {EXIT_UNMANAGED} \"A Windows service named $name exists that ACORN does not manage.\" }}; \
                 $credential = Get-Credential -UserName $account -Message \"Password for $account, which runs the ACORN service\"; \
                 if (-not $credential) {{ Fail {EXIT_CREDENTIAL_CANCELLED} 'The credential prompt was cancelled.' }}; \
                 $prior = @(); if ($existing) {{ $prior = @((Get-ItemProperty -LiteralPath $key -Name $grantValue -ErrorAction SilentlyContinue).$grantValue | Where-Object {{ $_ }}) }}; \
                 $priorOwn = $prior.Count -gt 0 -and $prior[0] -eq $userSid; \
                 if ($holding.Count -eq 0) {{ Set-LogonRight (@($rights) + ('*' + $userSid)); $grantedNow = $true; \
                 if ((Get-Holders @(Get-LogonRight) $forms).Count -eq 0) {{ Revoke-LogonRight $forms; Fail {EXIT_NO_LOGON_RIGHT} \"Windows did not keep the 'Log on as a service' right for $account.\" }} }}; \
                 if ($existing) {{ Stop-Service -Name $name -Force -ErrorAction SilentlyContinue; & $sc delete $name | Out-Null; {wait_for_removal}; \
                 if (Get-CimInstance -ClassName Win32_Service -Filter \"Name='$name'\") {{ Fail {EXIT_DELETE_PENDING} \"The earlier $name service is still marked for deletion.\" }} }}; \
                 New-Service -Name $name -BinaryPathName $binPath -DisplayName $display -Description $description -StartupType Automatic -Credential $credential | Out-Null; \
                 if ($grantedNow -or $priorOwn) {{ New-ItemProperty -LiteralPath $key -Name $grantValue -PropertyType MultiString -Value $forms -Force | Out-Null }}; \
                 if ($prior.Count -gt 0 -and -not $priorOwn) {{ Revoke-LogonRight $prior }}; \
                 & $sc failure $name reset= 86400 actions= restart/5000/restart/5000/restart/60000 | Out-Null; \
                 if ($LASTEXITCODE -ne 0) {{ Fail {EXIT_FAILED} \"sc.exe failure exited with $LASTEXITCODE.\" }}; \
                 & $sc sdset $name $sddl | Out-Null; \
                 if ($LASTEXITCODE -ne 0) {{ Fail {EXIT_FAILED} \"sc.exe sdset exited with $LASTEXITCODE.\" }}; \
                 try {{ Start-Service -Name $name }} catch {{ Fail {EXIT_START_FAILED} ('The service was registered but did not start: ' + $_.Exception.Message) }}; exit 0 \
                 }} catch {{ $message = $_.Exception.Message; \
                 if ($grantedNow -and -not (Get-CimInstance -ClassName Win32_Service -Filter \"Name='$name'\")) {{ try {{ Revoke-LogonRight $forms }} catch {{ }} }}; \
                 Fail {EXIT_FAILED} $message }}",
                prelude = prelude(),
            )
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
    /// Parse `whoami /user /fo csv /nh` and `whoami /groups /fo csv /nh` output.
    pub(crate) fn parse(user: &str, groups: &str) -> Option<Self> {
        let fields = |line: &str| line.trim().trim_matches('"').split("\",\"").map(str::to_string).collect::<Vec<_>>();
        let is_sid = |value: &String| value.starts_with("S-1-") && !value.contains(char::is_whitespace);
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
        let script = format!("$ErrorActionPreference = 'Stop'; {} -Name '{SERVICE_NAME}'", self.cmdlet());
        powershell(&script).and_then(|output| {
            let message = || first_line(&output.stderr).unwrap_or_else(|| format!("{} failed", self.cmdlet()));
            output.status.success().then_some(()).ok_or_else(|| io::Error::other(message()))
        })
    }
}
/// Map an elevated script's exit code to the result of `action`.
pub(crate) fn elevated_outcome(code: i32, action: &str) -> io::Result<()> {
    let no_logon_right = "Windows did not keep the 'Log on as a service' right that install granted; Group Policy may manage it on this computer";
    let unmanaged = format!("Refusing to {action} a Windows service named {SERVICE_NAME} that ACORN does not manage");
    let pending = format!("The earlier {SERVICE_NAME} service is still marked for deletion; close Services and Event Viewer, then retry");
    let failed = format!("Windows service {action} failed; the elevated window showed the cause");
    let not_started = format!(
        "{SERVICE_NAME} was registered but did not start. A logon failure means Windows rejected the password: for an account linked to a \
         Microsoft account, use that account's password, not a PIN, and turn off Windows Hello-only sign-in if it is on. Run acornd install \
         again to replace the registration, or acornd uninstall to remove it"
    );
    let failure = match code {
        | 0 => None,
        | EXIT_NO_LOGON_RIGHT => Some((ErrorKind::PermissionDenied, no_logon_right.to_string())),
        | EXIT_UNMANAGED => Some((ErrorKind::AlreadyExists, unmanaged)),
        | EXIT_CREDENTIAL_CANCELLED => Some((ErrorKind::Interrupted, "The credential prompt was cancelled".to_string())),
        | EXIT_DELETE_PENDING => Some((ErrorKind::Other, pending)),
        | EXIT_FAILED => Some((ErrorKind::Other, failed)),
        | EXIT_START_FAILED => Some((ErrorKind::Other, not_started)),
        | other => Some((ErrorKind::Other, format!("Windows service {action} exited with code {other}"))),
    };
    failure.map_or(Ok(()), |(kind, message)| Err(io::Error::new(kind, message)))
}
/// Run `script` through UAC in an elevated Windows PowerShell and return its exit code.
///
/// The script travels as `-EncodedCommand`, never through a file another process could change before it runs.
fn elevate(script: &str) -> io::Result<i32> {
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
                .and_then(|binary| ServiceAccount::current().map(|account| Registration { account, binary, config }))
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
/// Unelevated PowerShell command that runs `script` through UAC with the Windows PowerShell at `binary` and exits with its code.
pub(crate) fn launcher(script: &str, binary: &str) -> String {
    let bytes = script.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>();
    let encoded = BASE64.encode(&bytes);
    format!(
        "$ErrorActionPreference = 'Stop'; $p = Start-Process -FilePath {} -Verb RunAs -Wait -PassThru -ArgumentList '-NoLogo','-NoProfile','-EncodedCommand','{encoded}'; exit $p.ExitCode",
        literal(binary)
    )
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
/// Shared start of every elevated script: names, system binaries, failure reporting and the managed-service check.
fn prelude() -> String {
    format!(
        "$ErrorActionPreference = 'Stop'; $grantedNow = $false; \
         function Fail($code, $message) {{ Write-Host $message -ForegroundColor Red; Read-Host 'Press Enter to close' | Out-Null; exit $code }}; \
         function Test-Managed($service) {{ $text = [string]$service.Description; $text.EndsWith({marker}) }}; \
         function Get-LogonRight {{ $inf = Join-Path $env:TEMP \"acornd-rights-$PID.inf\"; \
         & $secedit /export /areas USER_RIGHTS /cfg $inf /quiet | Out-Null; \
         if ($LASTEXITCODE -ne 0) {{ throw \"secedit /export exited with $LASTEXITCODE.\" }}; \
         $line = Get-Content -LiteralPath $inf | Where-Object {{ $_ -like 'SeServiceLogonRight*' }} | Select-Object -First 1; \
         Remove-Item -LiteralPath $inf -Force; $values = @(); \
         if ($line) {{ $values = @((($line -split '=', 2)[1] -split ',') | ForEach-Object {{ $_.Trim() }} | Where-Object {{ $_ }}) }}; \
         $values }}; \
         function Set-LogonRight($values) {{ $inf = Join-Path $env:TEMP \"acornd-grant-$PID.inf\"; $db = Join-Path $env:TEMP \"acornd-grant-$PID.sdb\"; \
         Set-Content -LiteralPath $inf -Value ($header + (@($values) -join ',')) -Encoding Unicode; \
         & $secedit /configure /db $db /cfg $inf /areas USER_RIGHTS /quiet | Out-Null; $code = $LASTEXITCODE; \
         Remove-Item -LiteralPath $inf, $db -Force -ErrorAction SilentlyContinue; \
         Remove-Item -Path ($db -replace '\\.sdb$', '.jfm') -Force -ErrorAction SilentlyContinue; \
         if ($code -ne 0) {{ throw \"secedit /configure exited with $code.\" }} }}; \
         function Get-Holders($values, $forms) {{ @($values | Where-Object {{ $forms -contains $_.TrimStart('*') }}) }}; \
         function Revoke-LogonRight($forms) {{ Set-LogonRight @(Get-LogonRight | Where-Object {{ -not ($forms -contains $_.TrimStart('*')) }}) }}; \
         try {{ \
         $name = {name}; $display = {display}; $description = {description}; \
         $sc = Join-Path $env:SystemRoot {sc}; $secedit = Join-Path $env:SystemRoot {secedit}; \
         $key = {key}; $grantValue = {grant_value}; $header = {header}; ",
        marker = literal(MANAGED_MARKER),
        name = literal(SERVICE_NAME),
        display = literal(DISPLAY_NAME),
        description = literal(DESCRIPTION),
        sc = literal(SC),
        secedit = literal(SECEDIT),
        key = literal(SERVICE_KEY),
        grant_value = literal(GRANTED_LOGON_RIGHT),
        header = literal(LOGON_RIGHT_TEMPLATE),
    )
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
    format!(
        "{prelude}\
         $existing = Get-CimInstance -ClassName Win32_Service -Filter \"Name='$name'\"; \
         if (-not $existing) {{ exit 0 }}; \
         if (-not (Test-Managed $existing)) {{ Fail {EXIT_UNMANAGED} \"A Windows service named $name exists that ACORN does not manage.\" }}; \
         $granted = @((Get-ItemProperty -LiteralPath $key -Name $grantValue -ErrorAction SilentlyContinue).$grantValue | Where-Object {{ $_ }}); \
         Stop-Service -Name $name -Force -ErrorAction SilentlyContinue; \
         & $sc delete $name | Out-Null; \
         if ($LASTEXITCODE -ne 0) {{ Fail {EXIT_FAILED} \"sc.exe delete exited with $LASTEXITCODE.\" }}; \
         if ($granted.Count -gt 0) {{ Revoke-LogonRight $granted }}; exit 0 \
         }} catch {{ Fail {EXIT_FAILED} $_.Exception.Message }}",
        prelude = prelude(),
    )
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
