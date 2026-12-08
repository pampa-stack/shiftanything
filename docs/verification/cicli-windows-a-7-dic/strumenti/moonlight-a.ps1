$ErrorActionPreference='Stop'
$App='moonlight'; $Proc='Moonlight'; $Exes=@(); $Names=@('Moonlight'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct025\src\target\x86_64-pc-windows-msvc\release\examples\verify_moonlight_windows.exe'
V detect
V install, 'v6.1.0'
'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 20
Procs
Win
