$ErrorActionPreference='Stop'
$App='caesium'; $Proc='Caesium Image Compressor'; $Exes=@(); $Names=@('Caesium Image Compressor'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct025\src\target\x86_64-pc-windows-msvc\release\examples\verify_caesium_windows.exe'
V detect
V install, 'v2.8.4'
'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 20
Procs
Win
