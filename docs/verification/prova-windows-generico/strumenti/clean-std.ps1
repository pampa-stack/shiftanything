# Empties the standard user's own AppData (Local and Roaming, except the Microsoft folders) between two cycles: the apps' data and the launcher's
# download cache are the disk's biggest guests (Vibe alone downloads a 1.6 GB model on its first start). Exact base paths, the user's own, nothing else.
$ErrorActionPreference = 'SilentlyContinue'
foreach ($base in 'C:\Users\W5Std\AppData\Local', 'C:\Users\W5Std\AppData\Roaming') {
  if (Test-Path -LiteralPath $base) {
    Get-ChildItem -LiteralPath $base -Force | Where-Object { $_.Name -notin 'Microsoft', 'Temp' } | ForEach-Object { Remove-Item -LiteralPath $_.FullName -Recurse -Force }
  }
}
"STD_APPDATA_EMPTIED free GB: " + [math]::Round((Get-PSDrive C).Free / 1GB, 2)
