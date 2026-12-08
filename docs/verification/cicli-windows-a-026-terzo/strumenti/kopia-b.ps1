$ErrorActionPreference='Stop'
$App='kopia'; $Proc='KopiaUI'; $Exes=@(); $Names=@('KopiaUI'); $Prefix=$null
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
V update, 'v0.23.1'
V launch
Start-Sleep 40
Procs
Win
