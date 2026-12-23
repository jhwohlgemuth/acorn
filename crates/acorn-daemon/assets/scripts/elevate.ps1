# Run an encoded script through UAC and exit with its code.
param([string]$PowerShell, [string]$Encoded)
$ErrorActionPreference = 'Stop'
$process = Start-Process -FilePath $PowerShell -Verb RunAs -Wait -PassThru -ArgumentList '-NoLogo', '-NoProfile', '-EncodedCommand', $Encoded
exit $process.ExitCode
