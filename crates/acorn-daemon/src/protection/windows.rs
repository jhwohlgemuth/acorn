//! Windows security-descriptor checks through fixed system binaries.
use super::{query_script, user_from_whoami, ObjectKind, SecurityDescriptor};
use crate::util::constants::protection::{
    DIRECTORY_GRANTS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ, ICACLS, POWERSHELL, POWERSHELL_MODULES, WHOAMI,
};
use acorn_cmd::{args, cmd};
use std::env;
use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Output;

/// Security identifier of the user running the daemon.
///
/// Read with `whoami` rather than a .NET call, so it also works where PowerShell runs in Constrained Language Mode.
pub(crate) fn current_user() -> io::Result<String> {
    system_binary(env::var_os("SystemRoot"), WHOAMI)
        .and_then(|binary| cmd!(binary, args!["/user", "/fo", "csv", "/nh"]))
        .and_then(|output| {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let user = output.status.success().then(|| user_from_whoami(&stdout)).flatten();
            user.ok_or_else(|| io::Error::other("Cannot determine the current Windows user's security identifier with whoami"))
        })
}
/// Permission error for a path that is not owner-only, with a remediation hint for files.
fn denied(path: &Path, kind: ObjectKind) -> io::Error {
    let shown = path.display();
    let principals = "the current user, SYSTEM and Administrators";
    let remedy = format!("recreate it in the protected data directory, or run `icacls \"{shown}\" /reset` to inherit that directory's permissions");
    let message = match kind {
        | ObjectKind::Container => format!("{shown} could not be restricted to {principals}"),
        | ObjectKind::File => format!("{shown} must be owned by and accessible only to {principals}; {remedy}"),
    };
    io::Error::new(io::ErrorKind::PermissionDenied, message)
}
/// SDDL of each path, in order, read by one PowerShell process.
///
/// A PowerShell failure or incomplete output is reported as such, not as a permission problem.
fn descriptors(paths: &[&Path]) -> io::Result<Vec<String>> {
    let encoded = paths
        .iter()
        .map(|path| path.as_os_str().encode_wide().collect())
        .collect::<Vec<Vec<u16>>>();
    let script = query_script(&encoded);
    windows_powershell(args!["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", script]).and_then(|output| {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let lines = stdout
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect::<Vec<_>>();
        let complete = output.status.success() && lines.len() == paths.len();
        complete.then_some(lines).ok_or_else(|| {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let reason = stderr.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or("no output");
            io::Error::other(format!("Cannot read Windows security descriptors with PowerShell: {reason}"))
        })
    })
}
/// Run `icacls` on `directory` with `arguments`, requiring success.
fn icacls(directory: &Path, arguments: Vec<OsString>) -> io::Result<()> {
    system_binary(env::var_os("SystemRoot"), ICACLS)
        .and_then(|binary| cmd!(binary, arguments))
        .and_then(|output| {
            output
                .status
                .success()
                .then_some(())
                .ok_or_else(|| denied(directory, ObjectKind::Container))
        })
}
/// Open `path` for reading after verifying that it and its directory are owner-only.
///
/// The check runs while the returned handle is held. The handle shares only reading, so the file cannot be replaced,
/// renamed or deleted, and its directory cannot be renamed, between the check and the read.
/// Symbolic links and junctions are opened as themselves and rejected.
pub(crate) fn open_owner_only(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .and_then(|file| file.metadata().map(|metadata| (file, metadata.is_file())))
        .and_then(|(file, regular)| {
            let parent = path.parent().filter(|parent| !parent.as_os_str().is_empty());
            match (regular, parent) {
                | (true, Some(parent)) => {
                    let targets = [(parent, ObjectKind::Container), (path, ObjectKind::File)];
                    current_user().and_then(|user| verify(&user, &targets)).map(|()| file)
                }
                | _ => Err(denied(path, ObjectKind::File)),
            }
        })
}
/// Restrict `directory` to the current user, Owner Rights, SYSTEM and Administrators, then verify it.
///
/// This is the Windows counterpart of setting mode `0700` on the Unix data directory. When explicit entries for other
/// principals survive the restriction, the DACL is reset and restricted again.
pub(crate) fn protect_directory(directory: &Path) -> io::Result<()> {
    current_user().and_then(|user| {
        let targets = [(directory, ObjectKind::Container)];
        restrict(directory, &user)
            .and_then(|()| verify(&user, &targets))
            .or_else(|error| match error.kind() {
                | io::ErrorKind::PermissionDenied => reset_and_restrict(directory, &user, &targets),
                | _ => Err(error),
            })
    })
}
/// Reset `directory` to its inherited DACL, which drops explicit entries for other principals, then restrict and verify it again.
fn reset_and_restrict(directory: &Path, user: &str, targets: &[(&Path, ObjectKind)]) -> io::Result<()> {
    icacls(directory, args![directory, "/reset", "/Q"])
        .and_then(|()| restrict(directory, user))
        .and_then(|()| verify(user, targets))
}
/// Replace inherited entries of `directory` and grant the current user and trusted principals full, inheritable access.
fn restrict(directory: &Path, user: &str) -> io::Result<()> {
    let grant = format!("*{user}:(OI)(CI)F");
    icacls(directory, args![directory, "/inheritance:r", "/grant:r", grant, ..DIRECTORY_GRANTS, "/Q"])
}
/// Absolute, Unicode path of a Windows system binary under the system root.
///
/// Fails when the system root is unset, empty or relative, or when the joined path is not valid Unicode, rather than falling back to a guessed location or a lossy conversion.
pub(crate) fn system_binary(root: Option<OsString>, relative: &str) -> io::Result<String> {
    root.map(PathBuf::from)
        .filter(|root| root.is_absolute())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "SystemRoot must name an absolute Windows directory"))
        .and_then(|root| {
            root.join(relative)
                .into_os_string()
                .into_string()
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Windows system binary path is not valid Unicode"))
        })
}
/// Require every target to be owned by and accessible only to `user` and trusted system principals.
fn verify(user: &str, targets: &[(&Path, ObjectKind)]) -> io::Result<()> {
    let paths = targets.iter().map(|(path, _)| *path).collect::<Vec<_>>();
    descriptors(&paths).and_then(|sddls| {
        targets
            .iter()
            .zip(&sddls)
            .find(|((_, kind), sddl)| !SecurityDescriptor::parse(sddl).is_owner_only(user, *kind))
            .map_or(Ok(()), |((path, kind), _)| Err(denied(path, *kind)))
    })
}
/// Run Windows PowerShell from the system root with `arguments` and capture its output.
///
/// `PSModulePath` is set to Windows PowerShell's built-in modules. A value inherited from PowerShell 7 would make Windows
/// PowerShell load PowerShell 7's copies of built-in modules, which it cannot import, so `Get-Acl` and other cmdlets would fail.
pub(crate) fn windows_powershell(arguments: Vec<OsString>) -> io::Result<Output> {
    let root = env::var_os("SystemRoot");
    system_binary(root.clone(), POWERSHELL)
        .and_then(|binary| system_binary(root, POWERSHELL_MODULES).and_then(|modules| cmd!(binary, arguments; env: [("PSModulePath", modules)])))
}
