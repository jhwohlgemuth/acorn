//! Windows PowerShell scripts that the SSH adapter runs on a host.
use acorn_core::util::StringExt;

/// Script asset for a Windows SSH host.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum HostScript {
    /// Run a daemon command with the host's control copy of `acorn.exe`.
    Control,
    /// Create an owner-only transfer directory.
    CreateTransfer,
    /// Name the host's platform.
    Detect,
    /// Verify and install a transferred bundle, then keep its `acorn.exe` as the control copy.
    Install,
    /// Save standard input as a file in the transfer directory.
    Receive,
    /// Remove the transfer directory.
    RemoveTransfer,
    /// Run another script, turning a terminating error into text and exit code 1.
    Run,
}
impl HostScript {
    /// Call of this script with `parameters`, whose values must already be quoted for PowerShell.
    pub(super) fn call(self, parameters: &str) -> String {
        format!("& {{\n{}\n}} {parameters}", self.source().compact_lines("#"))
    }
    const fn source(self) -> &'static str {
        match self {
            | Self::Control => include_str!("../../../assets/scripts/daemon/control.ps1"),
            | Self::CreateTransfer => include_str!("../../../assets/scripts/daemon/create-transfer.ps1"),
            | Self::Detect => include_str!("../../../assets/scripts/daemon/detect.ps1"),
            | Self::Install => include_str!("../../../assets/scripts/daemon/install.ps1"),
            | Self::Receive => include_str!("../../../assets/scripts/daemon/receive.ps1"),
            | Self::RemoveTransfer => include_str!("../../../assets/scripts/daemon/remove-transfer.ps1"),
            | Self::Run => include_str!("../../../assets/scripts/daemon/run.ps1"),
        }
    }
}
