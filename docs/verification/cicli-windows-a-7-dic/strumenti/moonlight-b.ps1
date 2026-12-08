$ErrorActionPreference='Stop'
$App='moonlight'; $Proc='Moonlight'; $Exes=@(); $Names=@('Moonlight'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct025\src\target\x86_64-pc-windows-msvc\release\examples\verify_moonlight_windows.exe'
Close-App
V update, 'v6.2.0'
V launch
Start-Sleep 20
Procs
Win
