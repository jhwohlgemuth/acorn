# Run a daemon command with the host's control copy of acorn.exe, or the active release's copy when there is none.
param([string[]]$Arguments)
$acorn = "$data\remote-control\acorn.exe"
if (-not (Test-Path -LiteralPath $acorn)) {
    if (-not (Test-Path -LiteralPath "$data\active-release")) {
        throw 'No signed ACORN daemon release is installed on this host'
    }
    $release = (Get-Content -LiteralPath "$data\active-release" -TotalCount 1).Trim()
    $acorn = "$data\releases\$release\acorn.exe"
}
& $acorn daemon @Arguments
exit $LASTEXITCODE
