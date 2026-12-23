# Remove the transfer directory and everything in it.
param([string]$Id)
$directory = "$env:LOCALAPPDATA\acorn-transfer-$Id"
if (Test-Path -LiteralPath $directory) { Remove-Item -LiteralPath $directory -Recurse -Force }
