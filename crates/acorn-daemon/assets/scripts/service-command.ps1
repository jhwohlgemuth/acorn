# Command line that the service with this registry key runs.
param([string]$Key)
(Get-ItemProperty -LiteralPath $Key -Name ImagePath).ImagePath
