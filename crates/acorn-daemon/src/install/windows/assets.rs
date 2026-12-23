//! Windows PowerShell scripts that register, control and inspect the service.
use acorn_core::util::StringExt;

/// Script asset for the Windows service.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ServiceScript {
    /// Look up an account's name from its security identifier.
    AccountName,
    /// Read the command line of the registered service.
    Command,
    /// Start, stop or restart the service.
    Control,
    /// Run an encoded script through UAC.
    Elevate,
    /// Register, repoint or replace the service.
    Install,
    /// Settings and functions shared by the elevated scripts.
    Prelude,
    /// Print text as UTF-16 code units.
    QueryText,
    /// Remove the service.
    Uninstall,
}
impl ServiceScript {
    /// Every script asset.
    #[cfg(test)]
    pub(crate) const ALL: [Self; 8] = [
        Self::AccountName,
        Self::Command,
        Self::Control,
        Self::Elevate,
        Self::Install,
        Self::Prelude,
        Self::QueryText,
        Self::Uninstall,
    ];
    fn block(self) -> String {
        format!("{{\n{}\n}}", self.source().compact_lines("#"))
    }
    /// Call of this script with `parameters`, whose values must already be PowerShell expressions.
    pub(crate) fn call(self, parameters: &str) -> String {
        format!("& {} {parameters}", self.block())
    }
    /// Like [`Self::call`], but leaves the script's variables and functions defined for what follows.
    pub(crate) fn define(self, parameters: &str) -> String {
        format!(". {} {parameters}", self.block())
    }
    /// Text of the asset file.
    pub(crate) const fn source(self) -> &'static str {
        match self {
            | Self::AccountName => include_str!("../../../assets/scripts/account-name.ps1"),
            | Self::Command => include_str!("../../../assets/scripts/service-command.ps1"),
            | Self::Control => include_str!("../../../assets/scripts/control-service.ps1"),
            | Self::Elevate => include_str!("../../../assets/scripts/elevate.ps1"),
            | Self::Install => include_str!("../../../assets/scripts/install-service.ps1"),
            | Self::Prelude => include_str!("../../../assets/scripts/service-prelude.ps1"),
            | Self::QueryText => include_str!("../../../assets/scripts/query-text.ps1"),
            | Self::Uninstall => include_str!("../../../assets/scripts/uninstall-service.ps1"),
        }
    }
}
