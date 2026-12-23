# Create a transfer directory that only the current user and SYSTEM can open.
param([string]$Id)
$directory = "$env:LOCALAPPDATA\acorn-transfer-$Id"
New-Item -ItemType Directory -Path $directory | Out-Null
$sid = (& "$system\whoami.exe" /user /fo csv /nh | ConvertFrom-Csv -Header name, sid).sid
& "$system\icacls.exe" $directory /inheritance:r /grant:r "*${sid}:(OI)(CI)F" '*S-1-5-18:(OI)(CI)F' /Q | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'Cannot restrict the transfer directory' }
