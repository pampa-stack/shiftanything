$ErrorActionPreference='Stop'
$App='freac'; $Proc='freac'; $Exes=@(); $Names=@('fre:ac'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct025\src\target\x86_64-pc-windows-msvc\release\examples\verify_freac_windows.exe'
V detect
V install, 'v1.1.6'
'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 20
Procs
Win
