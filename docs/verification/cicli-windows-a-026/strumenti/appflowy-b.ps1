$ErrorActionPreference='Stop'
$App='appflowy'; $Proc='AppFlowy'; $Exes=@(); $Names=@('AppFlowy'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct026-third\src\target\x86_64-pc-windows-msvc\release\examples\verify_appflowy_windows.exe'
$env:SHIFT_WINDOWS_MSI_RELEASES='C:\sq\ct026-third\releases'
$marker='C:\sq\ct026-third\data-appflowy\synthetic.txt'
$own='C:\Users\Administrator\AppData\Local\ShiftAnything\apps\appflowy\AppFlowy.exe'
$p=@(Get-Process -Name AppFlowy -ErrorAction SilentlyContinue)
if (@($p | Where-Object { $_.Path -ne $own }).Count) { throw 'another AppFlowy process exists outside the installed path' }
$p | Stop-Process -Force
"CLOSED_OWN=$($p.Count)"
Start-Sleep 3
V update, '0.15.2'
V launch
Start-Sleep 25
Procs
Win
