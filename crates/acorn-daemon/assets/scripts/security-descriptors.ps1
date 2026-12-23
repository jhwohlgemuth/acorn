# Print the SDDL of each path, one per line.
# Uses only a cmdlet and a property read, so it also runs in Constrained Language Mode.
param([string[]]$Path)
$ErrorActionPreference = 'Stop'
foreach ($item in $Path) { (Get-Acl -LiteralPath $item).Sddl }
