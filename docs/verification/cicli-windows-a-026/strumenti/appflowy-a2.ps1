$ErrorActionPreference='Stop'
$App='appflowy'; $Proc='AppFlowy'; $Exes=@(); $Names=@('AppFlowy'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct026-third\src\target\x86_64-pc-windows-msvc\release\examples\verify_appflowy_windows.exe'
$env:SHIFT_WINDOWS_MSI_RELEASES='C:\sq\ct026-third\releases'
$marker='C:\sq\ct026-third\data-appflowy\synthetic.txt'
if (-not (Test-Path $marker)) { throw 'synthetic data missing from the first attempt' }
$before=(Get-FileHash -Algorithm SHA256 $marker).Hash.ToLowerInvariant()
$recorded=(Get-Content "$marker.sha256" -Raw).Trim()
if ($before -ne $recorded) { throw 'synthetic data changed before retry' }
"DATA_SHA256_BEFORE=$before"
V detect
V install, '0.15.1'
V launch
Start-Sleep 25
Procs
Win
