# Remove the service only when ACORN manages it, and revoke only a logon right that install recorded.
# Runs elevated, after service-prelude.ps1.
try {
    $existing = Get-OwnService
    if (-not $existing) { exit 0 }
    if (-not (Test-Managed $existing)) {
        Fail $exits.Unmanaged "A Windows service named $name exists that ACORN does not manage."
    }
    $granted = @((Get-ItemProperty -LiteralPath $key -Name $grantValue -ErrorAction SilentlyContinue).$grantValue | Where-Object { $_ })
    Stop-Own | Out-Null
    & $sc delete $name | Out-Null
    if ($LASTEXITCODE -ne 0) { Fail $exits.Failed "sc.exe delete exited with $LASTEXITCODE." }
    if ($granted.Count -gt 0) { Revoke-LogonRight $granted }
    exit 0
} catch {
    Fail $exits.Failed $_.Exception.Message
}
