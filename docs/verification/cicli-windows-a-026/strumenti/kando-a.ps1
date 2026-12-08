$ErrorActionPreference='Stop'
$App='kando'; $Proc='kando'; $Exes=@(); $Names=@('Kando'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct026-second\src\target\x86_64-pc-windows-msvc\release\examples\verify_kando_windows.exe'
$env:SHIFT_WINDOWS_MSI_RELEASES='C:\sq\ct026-second\releases'
$marker='C:\sq\ct026-second\marker-kando.txt'
V detect
V install, 'v3.0.0'
'synthetic user data' | Set-Content $marker
"MARKER_WRITTEN $marker"
V launch
Start-Sleep 20
Procs
Win
