# Run one of the other scripts on a Windows SSH host, reporting a terminating error as plain text with exit code 1.
#
# These files are sent on the SSH command line without indentation, blank lines or comment lines, so:
# - put a comment on its own line, never after code
# - do not use here-strings or strings that span lines
param([scriptblock]$Command)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$system = "$env:SystemRoot\System32"
# The daemon's owner-only data directory; its remote-control folder holds the host-side control copy.
$data = "$env:LOCALAPPDATA\ornl\acorn\data\daemon"
try {
    & $Command
} catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    exit 1
}
