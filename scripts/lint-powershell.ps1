# Lint tracked and new PowerShell files with PSScriptAnalyzer and check their formatting.
# `make pslint` runs this from the repository root; -Fix rewrites unformatted files instead of reporting them.
param([switch]$Fix)
$ErrorActionPreference = 'Stop'
if (-not (Get-Module -ListAvailable -Name PSScriptAnalyzer)) {
    Write-Host 'PSScriptAnalyzer not found, skipping'
    exit 0
}
$settings = @{
    ExcludeRules = @(
        # These scripts report to a person at a console, not to a pipeline.
        'PSAvoidUsingWriteHost',
        # Functions here are internal steps of a script, not cmdlets that need -WhatIf.
        'PSUseShouldProcessForStateChangingFunctions'
    )
    Rules        = @{
        # Windows PowerShell 5.1 runs these scripts on Windows hosts, even when PowerShell 7 lints them.
        PSUseCompatibleSyntax = @{ Enable = $true; TargetVersions = @('5.1') }
    }
}
# These define variables for a script that runs after them, which the analyzer cannot see.
$shared = @(
    'crates/acorn-cli/assets/scripts/daemon/run.ps1',
    'crates/acorn-daemon/assets/scripts/service-prelude.ps1'
)
$sharedOnly = @('PSReviewUnusedParameter', 'PSUseDeclaredVarsMoreThanAssignments')
# Shell completions are generated, so they are left out.
$files = @(git ls-files -co --exclude-standard -- '*.ps1' ':!completions' | Where-Object { Test-Path -LiteralPath $_ })
if ($LASTEXITCODE -ne 0 -or $files.Count -eq 0) { throw 'No PowerShell files found; run this from the repository root.' }
$findings = @(foreach ($file in $files) {
        # This style keeps `} else {` and `} catch {` on one line.
        # The formatter may write the platform's line endings, while the repository keeps LF.
        $text = (Get-Content -LiteralPath $file -Raw) -replace "`r`n", "`n"
        $formatted = (Invoke-Formatter -ScriptDefinition $text -Settings CodeFormattingOTBS) -replace "`r`n", "`n"
        if ($formatted -cne $text) {
            if ($Fix) {
                [IO.File]::WriteAllText((Resolve-Path -LiteralPath $file).ProviderPath, $formatted)
                Write-Host "Formatted $file"
            } else {
                "${file}: Not formatted; run: pwsh -File scripts/lint-powershell.ps1 -Fix"
            }
        }
        Invoke-ScriptAnalyzer -Path $file -Settings $settings |
            Where-Object { $file -notin $shared -or $_.RuleName -notin $sharedOnly } |
            ForEach-Object { "${file}:$($_.Line): $($_.Severity) [$($_.RuleName)] $($_.Message)" }
    })
$findings
Write-Host "$($findings.Count) finding(s) in $($files.Count) PowerShell file(s)."
exit [int]($findings.Count -gt 0)
