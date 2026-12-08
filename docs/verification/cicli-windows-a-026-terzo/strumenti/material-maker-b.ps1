$ErrorActionPreference='Stop'
$App='material-maker'; $Proc='material_maker'; $Exes=@(); $Names=@('Material Maker'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct026-third\src\target\x86_64-pc-windows-msvc\release\examples\verify_material_maker_windows.exe'
$env:APPDATA='C:\sq\ct026-third\profile-material-maker-cycle'
$env:SHIFT_WINDOWS_MSI_RELEASES='C:\sq\ct026-third\releases'
$marker='C:\sq\ct026-third\data-material-maker\synthetic.txt'
$own='C:\Users\Administrator\AppData\Local\ShiftAnything\apps\material-maker\material_maker.exe'
$p=@(Get-Process -Name material_maker -ErrorAction SilentlyContinue)
if (@($p | Where-Object { $_.Path -ne $own }).Count) { throw 'another material_maker process exists outside the installed path' }
$p | Stop-Process -Force
"CLOSED_OWN=$($p.Count)"
Start-Sleep 3
V update, '1.8'
V launch
Start-Sleep 40
Procs
Win
