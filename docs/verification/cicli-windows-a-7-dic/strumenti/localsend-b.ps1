$ErrorActionPreference='Stop'
$App='localsend'; $Proc='localsend_app'; $Exes=@(); $Names=@('LocalSend'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct025\src\target\x86_64-pc-windows-msvc\release\examples\verify_localsend_windows.exe'
Close-App
V update, 'v1.19.0'
V launch
Start-Sleep 20
Procs
Win
