# Start, stop or restart the service with the named cmdlet, which waits for it to finish.
param([string]$Cmdlet, [string]$Name)
$ErrorActionPreference = 'Stop'
& $Cmdlet -Name $Name
