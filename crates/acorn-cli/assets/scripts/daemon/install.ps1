# Check the transferred bundle, install it with its own acorn.exe, then keep that acorn.exe as the control copy.
param([string]$Id, [string]$Name, [string]$ArchiveHash, [string]$SignatureHash, [string]$Config)
$directory = "$env:LOCALAPPDATA\acorn-transfer-$Id"
$archive = "$directory\$Name"
$acorn = "$directory\acorn.exe"
if ((Get-FileHash -LiteralPath $archive).Hash -ne $ArchiveHash) {
    throw 'Transferred bundle differs from the local copy'
}
if ((Get-FileHash -LiteralPath "$archive.minisig").Hash -ne $SignatureHash) {
    throw 'Transferred signature differs from the local copy'
}
& "$system\tar.exe" -xzf $archive -C $directory acorn.exe
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $acorn daemon verify-bundle $archive
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $acorn daemon install --config $Config --bundle $archive
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$control = "$data\remote-control"
$next = "$control\acorn.next.exe"
# Windows refuses to replace the control copy while it runs, so retry, then only warn: the release is already installed.
foreach ($i in 1..20) {
    try {
        New-Item -ItemType Directory -Path $control -Force | Out-Null
        Copy-Item -LiteralPath $acorn -Destination $next -Force
        Move-Item -LiteralPath $next -Destination "$control\acorn.exe" -Force
        break
    } catch {
        if ($i -lt 20) {
            Start-Sleep -Milliseconds 250
        } else {
            Remove-Item -LiteralPath $next -Force -ErrorAction SilentlyContinue
            [Console]::Error.WriteLine('The release is installed, but the SSH control copy was not updated: ' + $_.Exception.Message)
        }
    }
}
