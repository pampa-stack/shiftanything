$ErrorActionPreference='Stop'
$App='furnace'; $Proc='furnace'; $Exes=@(); $Names=@('Furnace'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct026-third\src\target\x86_64-pc-windows-msvc\release\examples\verify_furnace_windows.exe'
$env:SHIFT_WINDOWS_MSI_RELEASES='C:\sq\ct026-third\releases'
$marker='C:\sq\ct026-third\data-furnace\synthetic.txt'
New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null
if (Test-Path $marker) { throw 'synthetic data already exists' }
'synthetic user data' | Set-Content $marker
$before=(Get-FileHash -Algorithm SHA256 $marker).Hash.ToLowerInvariant()
Set-Content -Path "$marker.sha256" -Value $before -Encoding ASCII
"DATA_SHA256_BEFORE=$before"
V detect
V install, 'v0.6.8.2'
V launch
Start-Sleep 20
Procs
Win
