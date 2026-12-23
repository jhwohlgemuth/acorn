//! Windows Service Control Manager registration constants.

/// Service description, ending with the marker that identifies a service ACORN manages.
pub(crate) const DESCRIPTION: &str = "Serves ACORN APIs and configured jobs for one user. [Managed by ACORN]";
/// Service display name.
pub(crate) const DISPLAY_NAME: &str = "ACORN persistent service";
/// Integrity-level groups of a process that already runs with administrator rights: high and system.
pub(crate) const ELEVATED_LEVELS: [&str; 2] = ["S-1-16-12288", "S-1-16-16384"];
/// Elevated script exit code: the credential prompt was cancelled.
pub(crate) const EXIT_CREDENTIAL_CANCELLED: i32 = 12;
/// Elevated script exit code: an earlier service is still marked for deletion.
pub(crate) const EXIT_DELETE_PENDING: i32 = 13;
/// Elevated script exit code: another registration step failed; the elevated window shows why.
pub(crate) const EXIT_FAILED: i32 = 20;
/// Elevated script exit code: the account's password is needed, but an SSH session cannot show the credential prompt.
pub(crate) const EXIT_NEEDS_DESKTOP: i32 = 15;
/// Elevated script exit code: Windows did not keep the `SeServiceLogonRight` user right that install granted.
pub(crate) const EXIT_NO_LOGON_RIGHT: i32 = 10;
/// Elevated script exit code: the service was registered but did not start, usually because Windows rejected the password.
pub(crate) const EXIT_START_FAILED: i32 = 14;
/// Elevated script exit code: an `acornd` service that ACORN does not manage already exists.
pub(crate) const EXIT_UNMANAGED: i32 = 11;
/// Service registry value listing the forms (SID, `DOMAIN\\user`, `user`) of the account whose `SeServiceLogonRight` install granted, so
/// uninstall revokes only that grant; `secedit /export` may list a local account by name rather than by SID.
pub(crate) const GRANTED_LOGON_RIGHT: &str = "AcornGrantedLogonRight";
/// Security template `secedit /configure` applies to set the `SeServiceLogonRight` list, which follows this text.
pub(crate) const LOGON_RIGHT_TEMPLATE: &str =
    "[Unicode]\r\nUnicode=yes\r\n[Version]\r\nsignature=\"$CHICAGO$\"\r\nRevision=1\r\n[Privilege Rights]\r\nSeServiceLogonRight = ";
/// Marker at the end of [`DESCRIPTION`] that identifies a service ACORN manages.
pub(crate) const MANAGED_MARKER: &str = "[Managed by ACORN]";
/// `sc.exe` path relative to the system root.
pub(crate) const SC: &str = r"System32\sc.exe";
/// `sc.exe` exit code for a service that does not exist (`ERROR_SERVICE_DOES_NOT_EXIST`).
pub(crate) const SC_SERVICE_MISSING: i32 = 1060;
/// `secedit.exe` path relative to the system root.
pub(crate) const SECEDIT: &str = r"System32\secedit.exe";
/// Service access the selected user gets: query configuration and status, enumerate dependents, start, stop, interrogate and read control.
pub(crate) const SELECTED_USER_RIGHTS: &str = "CCLCSWRPWPLORC";
/// Default service DACL entries for SYSTEM, Administrators, interactive and service users, before the selected user's entry.
pub(crate) const SERVICE_DACL: &str =
    "D:(A;;CCLCSWRPWPDTLOCRRC;;;SY)(A;;CCDCLCSWRPWPDTLOCRSDRCWDWO;;;BA)(A;;CCLCSWLOCRRC;;;IU)(A;;CCLCSWLOCRRC;;;SU)";
/// PowerShell registry path of the service's key.
pub(crate) const SERVICE_KEY: &str = r"HKLM:\SYSTEM\CurrentControlSet\Services\acornd";
/// Windows service name.
pub(crate) const SERVICE_NAME: &str = "acornd";
/// Default service SACL, auditing failed access by anyone.
pub(crate) const SERVICE_SACL: &str = "S:(AU;FA;CCDCLCSWRPWPDTLOCRSDRCWDWO;;;WD)";
/// Environment variable the OpenSSH server sets for every session.
pub(crate) const SSH_SESSION: &str = "SSH_CONNECTION";
