# Settings and functions shared by the elevated scripts, which install/windows dot-sources before the script itself.
#
# Every script in this directory is passed on a command line without indentation, blank lines or comment lines, so:
# - put a comment on its own line, never after code
# - do not use here-strings or strings that span lines
param(
    [string]$Name,
    [string]$Display,
    [string]$Description,
    [string]$Marker,
    [string]$Key,
    [string]$GrantValue,
    [string]$Header,
    [string]$ServiceControl,
    [string]$SecurityEditor,
    [hashtable]$Exits
)
$ErrorActionPreference = 'Stop'
$sc = Join-Path $env:SystemRoot $ServiceControl
$secedit = Join-Path $env:SystemRoot $SecurityEditor
# An SSH session shows no window, so nothing may wait for a key press and only the failure message is reported.
$remote = [bool]$env:SSH_CONNECTION
if ($remote) { $WarningPreference = 'SilentlyContinue' }
function Fail($code, $message) {
    Write-Host $message -ForegroundColor Red
    if (-not $remote) { Read-Host 'Press Enter to close' | Out-Null }
    exit $code
}
function Get-OwnService { Get-CimInstance -ClassName Win32_Service -Filter "Name='$name'" }
function Test-Managed($service) {
    $text = [string]$service.Description
    $text.EndsWith($marker)
}
# Stop-Service alone waits for as long as a service reports that it is stopping, so the waiting happens here.
# The limit of 40 seconds leaves room for the 20 seconds that acornd allows itself to stop.
function Stop-Own {
    foreach ($i in 1..80) {
        Stop-Service -Name $name -Force -NoWait -ErrorAction SilentlyContinue
        if ((Get-Service -Name $name).Status -eq 'Stopped') { return $true }
        Start-Sleep -Milliseconds 500
    }
    $false
}
function Get-LogonRight {
    $inf = Join-Path $env:TEMP "acornd-rights-$PID.inf"
    & $secedit /export /areas USER_RIGHTS /cfg $inf /quiet | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "secedit /export exited with $LASTEXITCODE." }
    $line = Get-Content -LiteralPath $inf | Where-Object { $_ -like 'SeServiceLogonRight*' } | Select-Object -First 1
    Remove-Item -LiteralPath $inf -Force
    $values = @()
    if ($line) {
        $values = @((($line -split '=', 2)[1] -split ',') | ForEach-Object { $_.Trim() } | Where-Object { $_ })
    }
    $values
}
function Set-LogonRight($values) {
    $inf = Join-Path $env:TEMP "acornd-grant-$PID.inf"
    $db = Join-Path $env:TEMP "acornd-grant-$PID.sdb"
    Set-Content -LiteralPath $inf -Value ($header + (@($values) -join ',')) -Encoding Unicode
    & $secedit /configure /db $db /cfg $inf /areas USER_RIGHTS /quiet | Out-Null
    $code = $LASTEXITCODE
    Remove-Item -LiteralPath $inf, $db -Force -ErrorAction SilentlyContinue
    Remove-Item -Path ($db -replace '\.sdb$', '.jfm') -Force -ErrorAction SilentlyContinue
    if ($code -ne 0) { throw "secedit /configure exited with $code." }
}
function Get-Holder($values, $forms) {
    @($values | Where-Object { $forms -contains $_.TrimStart('*') })
}
function Revoke-LogonRight($forms) {
    Set-LogonRight @(Get-LogonRight | Where-Object { -not ($forms -contains $_.TrimStart('*')) })
}
