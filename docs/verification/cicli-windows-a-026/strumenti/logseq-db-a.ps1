$ErrorActionPreference='Stop'
$App='logseq-db'; $Proc='Logseq'; $Exes=@(); $Names=@('Logseq DB'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct026-third\src\target\x86_64-pc-windows-msvc\release\examples\verify_logseq_db_windows.exe'
$env:SHIFT_WINDOWS_MSI_RELEASES='C:\sq\ct026-third\releases'
$env:APPDATA='C:\sq\ct026-third\profile-logseq'
$marker='C:\sq\ct026-third\profile-logseq\electron\shift-synthetic-data.txt'
New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null
if (Test-Path $marker) { throw 'synthetic data already exists' }
'synthetic user data' | Set-Content $marker
$before=(Get-FileHash -Algorithm SHA256 $marker).Hash.ToLowerInvariant()
Set-Content -Path "$marker.sha256" -Value $before -Encoding ASCII
"DATA_SHA256_BEFORE=$before"
"PROFILE=$env:APPDATA"
V detect
V install, '2.0.3'
V launch
Start-Sleep 25
Procs
Win
