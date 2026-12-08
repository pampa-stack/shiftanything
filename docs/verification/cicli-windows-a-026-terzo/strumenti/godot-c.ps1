$ErrorActionPreference='Stop'
$App='godot-engine'; $Proc='Godot_v4.7.2-stable_win64'; $Exes=@('C:\Users\Administrator\AppData\Local\ShiftAnything\apps\godot-engine\Godot_v4.7.2-stable_win64.exe'); $Names=@('Godot Engine - Project Manager'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct026-third\src\target\x86_64-pc-windows-msvc\release\examples\verify_godot_windows.exe'
$env:APPDATA='C:\sq\ct026-third\profile-godot-engine-cycle'
$env:SHIFT_WINDOWS_MSI_RELEASES='C:\sq\ct026-third\releases'
$marker='C:\sq\ct026-third\data-godot-engine\synthetic.txt'
$own='C:\Users\Administrator\AppData\Local\ShiftAnything\apps\godot-engine\Godot_v4.7.2-stable_win64.exe'
$p=@(Get-Process -Name Godot_v4.7.2-stable_win64 -ErrorAction SilentlyContinue)
if (@($p | Where-Object { $_.Path -ne $own }).Count) { throw 'another Godot_v4.7.1-stable_win64 process exists outside the installed path' }
$p | Stop-Process -Force
"CLOSED_OWN=$($p.Count)"
Start-Sleep 3
V uninstall
V detect
Check
$before=(Get-Content "$marker.sha256" -Raw).Trim()
$after=(Get-FileHash -Algorithm SHA256 $marker).Hash.ToLowerInvariant()
"DATA_SHA256_BEFORE=$before"
"DATA_SHA256_AFTER=$after"
"DATA_SHA256_MATCH=$($before -eq $after)"
if ($before -ne $after) { throw 'synthetic data changed' }
"APP_DIR_PRESENT=$(Test-Path 'C:\Users\Administrator\AppData\Local\ShiftAnything\apps\godot-engine')"
"PROCESSES_LEFT=$(@(Get-Process -Name Godot_v4.7.2-stable_win64 -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $own }).Count)"
