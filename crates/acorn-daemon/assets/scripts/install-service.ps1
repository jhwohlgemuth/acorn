# Check the logon right, repoint or replace only a managed service, then register, protect and start it.
# Runs elevated, after service-prelude.ps1.
param([string]$Account, [string]$UserSid, [string]$BinPath, [string]$Sddl, [string[]]$Sids)
# sc.exe start exit codes: ERROR_SERVICE_ALREADY_RUNNING and ERROR_SERVICE_LOGON_FAILED.
$alreadyRunning = 1056
$logonFailed = 1069
$grantedNow = $false
function Set-ServicePolicy($descriptor) {
    & $sc failure $name reset= 86400 actions= restart/5000/restart/5000/restart/60000 | Out-Null
    if ($LASTEXITCODE -ne 0) { Fail $exits.Failed "sc.exe failure exited with $LASTEXITCODE." }
    & $sc sdset $name $descriptor | Out-Null
    if ($LASTEXITCODE -ne 0) { Fail $exits.Failed "sc.exe sdset exited with $LASTEXITCODE." }
}
try {
    $rights = @(Get-LogonRight)
    $short = ($account -split '\\')[-1]
    $forms = @($userSid, $account, $short)
    $holding = Get-Holder $rights (@($sids) + $account + $short)
    $existing = Get-OwnService
    if ($existing -and -not (Test-Managed $existing)) {
        Fail $exits.Unmanaged "A Windows service named $name exists that ACORN does not manage."
    }
    $owner = ''
    if ($existing) { $owner = [string]$existing.StartName }
    if ($owner.StartsWith('.\')) { $owner = $env:COMPUTERNAME + $owner.Substring(1) }
    # A service that already runs as this account only gets new paths, which keeps its stored credential.
    if ($existing -and $owner -eq $account) {
        $priorPath = [string]$existing.PathName
        if (-not (Stop-Own)) { Fail $exits.Failed "The $name service did not stop, so it was not changed." }
        $changed = Invoke-CimMethod -InputObject $existing -MethodName Change -Arguments @{ PathName = $binPath; StartMode = 'Automatic' }
        if ($changed.ReturnValue -ne 0) { Fail $exits.Failed "Changing the $name service failed with code $($changed.ReturnValue)." }
        Set-ServicePolicy $sddl
        # Windows restarts a crashed service on its own, perhaps from the earlier paths, so one that already runs is started again.
        foreach ($i in 1..3) {
            & $sc start $name | Out-Null
            $started = $LASTEXITCODE
            if ($started -ne $alreadyRunning) { break }
            Stop-Own | Out-Null
        }
        if ($started -eq 0) {
            foreach ($i in 1..60) {
                if ((Get-Service -Name $name).Status -eq 'Running') { exit 0 }
                Start-Sleep -Milliseconds 500
            }
            Fail $exits.StartFailed 'The service was updated but did not keep running.'
        }
        if ($started -ne $logonFailed) { Fail $exits.StartFailed "The service was updated but sc.exe start exited with $started." }
        $restored = Invoke-CimMethod -InputObject $existing -MethodName Change -Arguments @{ PathName = $priorPath }
        if ($restored.ReturnValue -ne 0) {
            Fail $exits.Failed "Windows rejected the stored credential, and restoring the earlier $name paths failed with code $($restored.ReturnValue)."
        }
        if ($remote) { Fail $exits.NeedsDesktop "Windows rejected the stored password for $account. The $name service keeps its earlier paths but is stopped." }
    }
    if ($remote) { Fail $exits.NeedsDesktop "Registering $name needs the password for $account." }
    $credential = Get-Credential -UserName $account -Message "Password for $account, which runs the ACORN service"
    if (-not $credential) { Fail $exits.CredentialCancelled 'The credential prompt was cancelled.' }
    $prior = @()
    if ($existing) {
        $prior = @((Get-ItemProperty -LiteralPath $key -Name $grantValue -ErrorAction SilentlyContinue).$grantValue | Where-Object { $_ })
    }
    $priorOwn = $prior.Count -gt 0 -and $prior[0] -eq $userSid
    if ($holding.Count -eq 0) {
        Set-LogonRight (@($rights) + ('*' + $userSid))
        $grantedNow = $true
        if ((Get-Holder @(Get-LogonRight) $forms).Count -eq 0) {
            Revoke-LogonRight $forms
            Fail $exits.NoLogonRight "Windows did not keep the 'Log on as a service' right for $account."
        }
    }
    if ($existing) {
        Stop-Own | Out-Null
        & $sc delete $name | Out-Null
        foreach ($i in 1..40) {
            if (-not (Get-OwnService)) { break }
            Start-Sleep -Milliseconds 250
        }
        if (Get-OwnService) { Fail $exits.DeletePending "The earlier $name service is still marked for deletion." }
    }
    New-Service -Name $name -BinaryPathName $binPath -DisplayName $display -Description $description -StartupType Automatic -Credential $credential | Out-Null
    # Uninstall revokes only a grant recorded here.
    if ($grantedNow -or $priorOwn) {
        New-ItemProperty -LiteralPath $key -Name $grantValue -PropertyType MultiString -Value $forms -Force | Out-Null
    }
    if ($prior.Count -gt 0 -and -not $priorOwn) { Revoke-LogonRight $prior }
    Set-ServicePolicy $sddl
    try {
        Start-Service -Name $name
    } catch {
        Fail $exits.StartFailed ('The service was registered but did not start: ' + $_.Exception.Message)
    }
    exit 0
} catch {
    $message = $_.Exception.Message
    if ($grantedNow -and -not (Get-OwnService)) {
        try {
            Revoke-LogonRight $forms
        } catch {
            $message += " Removing the 'Log on as a service' right again also failed: $($_.Exception.Message)"
        }
    }
    Fail $exits.Failed $message
}
