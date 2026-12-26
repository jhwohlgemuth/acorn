//! Environment variable names passed to the processes that acornd starts.

/// Variables that an agent needs besides [`PLATFORM_VARIABLES`]: where to find programs, and where it keeps its sign-in.
pub(crate) const AGENT_VARIABLES: [&str; 12] = [
    "COMSPEC",
    "HOMEDRIVE",
    "HOMEPATH",
    "LANG",
    "LC_ALL",
    "PATH",
    "PATHEXT",
    "ProgramData",
    "SystemDrive",
    "USER",
    "XDG_CACHE_HOME",
    "XDG_STATE_HOME",
];
/// Variables the service needs to find its directories, certificates and system libraries.
pub(crate) const PLATFORM_VARIABLES: [&str; 13] = [
    "APPDATA",
    "HOME",
    "LOCALAPPDATA",
    "SSL_CERT_DIR",
    "SSL_CERT_FILE",
    "SystemRoot",
    "TEMP",
    "TMP",
    "TMPDIR",
    "USERPROFILE",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_RUNTIME_DIR",
];
/// Variables that name the proxy for a hosted provider. Programs read them in either case.
pub(crate) const PROXY_VARIABLES: [&str; 4] = ["ALL_PROXY", "HTTPS_PROXY", "HTTP_PROXY", "NO_PROXY"];
