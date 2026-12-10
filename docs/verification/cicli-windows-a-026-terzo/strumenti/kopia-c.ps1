$ErrorActionPreference='Stop'
$App='kopia'; $Proc='KopiaUI'; $Exes=@('C:\sq\ct026-third\kopia-runner\ShiftAnythingData\data\apps\kopia\KopiaUI.exe'); $Names=@('KopiaUI'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct026-third\kopia-runner\verify_kopia_windows.exe'
$env:APPDATA='C:\sq\ct026-third\profile-kopia-cycle'
$env:LOCALAPPDATA='C:\sq\ct026-third\local-kopia-cycle'
$env:SHIFT_WINDOWS_MSI_RELEASES='C:\sq\ct026-third\releases'
$marker='C:\sq\ct026-third\data-kopia\synthetic.txt'
$own='C:\sq\ct026-third\kopia-runner\ShiftAnythingData\data\apps\kopia\KopiaUI.exe'
$p=@(Get-Process -Name KopiaUI,kopia -ErrorAction SilentlyContinue)
$root=Split-Path $own
if (@($p | Where-Object { -not $_.Path.StartsWith($root + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase) }).Count) { throw 'another KopiaUI process exists outside the installed path' }
$p | Stop-Process -Force -ErrorAction SilentlyContinue
"CLOSED_OWN=$($p.Count)"
Start-Sleep 3
if (@(Get-Process -Name KopiaUI,kopia -ErrorAction SilentlyContinue | Where-Object { $_.Path.StartsWith($root + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase) }).Count) { throw 'owned processes remain' }
V uninstall
V detect
Check
$before=(Get-Content "$marker.sha256" -Raw).Trim()
$after=(Get-FileHash -Algorithm SHA256 $marker).Hash.ToLowerInvariant()
"DATA_SHA256_BEFORE=$before"
"DATA_SHA256_AFTER=$after"
"DATA_SHA256_MATCH=$($before -eq $after)"
if ($before -ne $after) { throw 'synthetic data changed' }
"APP_DIR_PRESENT=$(Test-Path 'C:\sq\ct026-third\kopia-runner\ShiftAnythingData\data\apps\kopia')"
"PROCESSES_LEFT=$(@(Get-Process -Name KopiaUI,kopia -ErrorAction SilentlyContinue | Where-Object { $_.Path.StartsWith($root + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase) }).Count)"
