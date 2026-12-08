$ErrorActionPreference='Stop'
$App='cutter'; $Proc='cutter'; $Exes=@(); $Names=@('Welcome to Cutter'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct026-third\src\target\x86_64-pc-windows-msvc\release\examples\verify_cutter_windows.exe'
$env:APPDATA='C:\sq\ct026-third\profile-cutter-cycle'
$env:SHIFT_WINDOWS_MSI_RELEASES='C:\sq\ct026-third\releases'
$marker='C:\sq\ct026-third\data-cutter\synthetic.txt'
$own='C:\Users\Administrator\AppData\Local\ShiftAnything\apps\cutter\cutter.exe'
$p=@(Get-Process -Name cutter -ErrorAction SilentlyContinue)
if (@($p | Where-Object { $_.Path -ne $own }).Count) { throw 'another cutter process exists outside the installed path' }
$p | Stop-Process -Force
"CLOSED_OWN=$($p.Count)"
Start-Sleep 3
V update, 'v2.5.0'
V launch
Start-Sleep 40
Procs
Win
