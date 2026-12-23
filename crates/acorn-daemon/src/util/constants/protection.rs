//! Windows owner-only protection constants for the daemon token and data directory.

/// Access control entry types that only deny access.
#[cfg(any(windows, test))]
pub(crate) const DENY_TYPES: [&str; 3] = ["D", "OD", "XD"];
/// Owner-only grants applied with `icacls` besides the current user's: Owner Rights, SYSTEM and Administrators, inherited by new children.
#[cfg(windows)]
pub(crate) const DIRECTORY_GRANTS: [&str; 3] = ["*S-1-3-4:(OI)(CI)F", "*S-1-5-18:(OI)(CI)F", "*S-1-5-32-544:(OI)(CI)F"];
/// `FILE_FLAG_OPEN_REPARSE_POINT`: open a symbolic link or junction itself instead of its target.
#[cfg(windows)]
pub(crate) const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
/// `FILE_SHARE_READ`: while the token is open, others may read it but not write, rename or delete it or its directory.
#[cfg(windows)]
pub(crate) const FILE_SHARE_READ: u32 = 0x0000_0001;
/// `icacls` path relative to the system root, used instead of a `PATH` lookup.
#[cfg(windows)]
pub(crate) const ICACLS: &str = r"System32\icacls.exe";
/// Windows PowerShell path relative to the system root, used instead of a `PATH` lookup.
#[cfg(windows)]
pub(crate) const POWERSHELL: &str = r"System32\WindowsPowerShell\v1.0\powershell.exe";
/// Windows PowerShell's built-in module directory relative to the system root.
#[cfg(windows)]
pub(crate) const POWERSHELL_MODULES: &str = r"System32\WindowsPowerShell\v1.0\Modules";
/// Script that prints the security descriptor of each path it is given.
#[cfg(any(windows, test))]
pub(crate) const SECURITY_DESCRIPTORS: &str = include_str!("../../../assets/scripts/security-descriptors.ps1");
/// Principals, besides the current user, that may own a protected file.
///
/// `LA` is the SDDL alias for the built-in local Administrator account, a member of Administrators.
#[cfg(any(windows, test))]
pub(crate) const TRUSTED_OWNERS: [&str; 5] = ["BA", "LA", "S-1-5-18", "S-1-5-32-544", "SY"];
/// Principals, besides the current user, that may hold access to a protected file.
///
/// `LA` is the SDDL alias for the built-in local Administrator account, a member of Administrators.
#[cfg(any(windows, test))]
pub(crate) const TRUSTED_TRUSTEES: [&str; 7] = ["BA", "LA", "OW", "S-1-3-4", "S-1-5-18", "S-1-5-32-544", "SY"];
/// `whoami` path relative to the system root, used to read the current user's security identifier.
#[cfg(windows)]
pub(crate) const WHOAMI: &str = r"System32\whoami.exe";
