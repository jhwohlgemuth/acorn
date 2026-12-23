# Save standard input as a new file in the transfer directory.
param([string]$Id, [string]$Name)
$source = [Console]::OpenStandardInput()
$target = [IO.File]::Open("$env:LOCALAPPDATA\acorn-transfer-$Id\$Name", 'CreateNew')
try { $source.CopyTo($target) } finally { $target.Dispose() }
