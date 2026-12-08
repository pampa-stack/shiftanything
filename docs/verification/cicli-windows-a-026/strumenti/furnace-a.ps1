$ErrorActionPreference='Stop'
$App='furnace'; $Proc='furnace'; $Exes=@(); $Names=@('Furnace'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct026-second\src\target\x86_64-pc-windows-msvc\release\examples\verify_furnace_windows.exe'
$env:SHIFT_WINDOWS_MSI_RELEASES='C:\sq\ct026-second\releases'
$marker='C:\sq\ct026-second\marker-furnace.txt'
V detect
V install, 'v0.6.8.2'
'synthetic user data' | Set-Content $marker
"MARKER_WRITTEN $marker"
V launch
Start-Sleep 20
Procs
Win
