# Print the text a query returns as UTF-16 code units, because piped text loses characters outside the OEM code page.
param([scriptblock]$Query)
$ErrorActionPreference = 'Stop'
([int[]][char[]][string](& $Query)) -join ','
