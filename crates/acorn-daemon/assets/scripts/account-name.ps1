# Name of the account with this security identifier, as DOMAIN\user.
param([string]$Sid)
New-CimInstance -ClientOnly -ClassName Win32_SID -Property @{ SID = $Sid } -Key SID |
    Get-CimInstance |
    ForEach-Object { $_.ReferencedDomainName + '\' + $_.AccountName }
