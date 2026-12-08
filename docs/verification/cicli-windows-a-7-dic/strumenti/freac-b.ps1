$ErrorActionPreference='Stop'
$App='freac'; $Proc='freac'; $Exes=@(); $Names=@('fre:ac'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct025\src\target\x86_64-pc-windows-msvc\release\examples\verify_freac_windows.exe'
Close-App
V update, 'v1.1.7'
V launch
Start-Sleep 20
Procs
Win
