$ErrorActionPreference='Stop'
$App='caesium'; $Proc='Caesium Image Compressor'; $Exes=@(); $Names=@('Caesium Image Compressor'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct025\src\target\x86_64-pc-windows-msvc\release\examples\verify_caesium_windows.exe'
Close-App
V update, 'v2.8.5'
V launch
Start-Sleep 20
Procs
Win
