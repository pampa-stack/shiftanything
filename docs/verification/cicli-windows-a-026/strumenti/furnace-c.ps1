$ErrorActionPreference='Stop'
$App='furnace'; $Proc='furnace'; $Exes=@('C:\Users\Administrator\AppData\Local\ShiftAnything\apps\furnace\furnace.exe'); $Names=@('Furnace'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct026-second\src\target\x86_64-pc-windows-msvc\release\examples\verify_furnace_windows.exe'
$env:SHIFT_WINDOWS_MSI_RELEASES='C:\sq\ct026-second\releases'
$marker='C:\sq\ct026-second\marker-furnace.txt'
$own='C:\Users\Administrator\AppData\Local\ShiftAnything\apps\furnace\furnace.exe'
$p=@(Get-Process -Name furnace -ErrorAction SilentlyContinue)
if (@($p | Where-Object { $_.Path -ne $own }).Count) { throw 'another Furnace process exists outside the installed path' }
$p | Stop-Process -Force
"CLOSED_OWN=$($p.Count)"
Start-Sleep 3
V uninstall
V detect
Check
"APP_DIR_PRESENT=$(Test-Path 'C:\Users\Administrator\AppData\Local\ShiftAnything\apps\furnace')"
"PROCESSES_LEFT=$(@(Get-Process -Name furnace -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $own }).Count)"
