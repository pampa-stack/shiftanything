$ErrorActionPreference='Stop'
$App='kando'; $Proc='kando'; $Exes=@('C:\Users\Administrator\AppData\Local\ShiftAnything\apps\kando\kando.exe'); $Names=@('Kando'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct026-second\src\target\x86_64-pc-windows-msvc\release\examples\verify_kando_windows.exe'
$env:SHIFT_WINDOWS_MSI_RELEASES='C:\sq\ct026-second\releases'
$marker='C:\sq\ct026-second\marker-kando.txt'
$own='C:\Users\Administrator\AppData\Local\ShiftAnything\apps\kando\kando.exe'
$p=@(Get-Process -Name kando -ErrorAction SilentlyContinue)
if (@($p | Where-Object { $_.Path -ne $own }).Count) { throw 'another Kando process exists outside the installed path' }
$p | Stop-Process -Force
"CLOSED_OWN=$($p.Count)"
Start-Sleep 3
V uninstall
V detect
Check
"APP_DIR_PRESENT=$(Test-Path 'C:\Users\Administrator\AppData\Local\ShiftAnything\apps\kando')"
"PROCESSES_LEFT=$(@(Get-Process -Name kando -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $own }).Count)"
