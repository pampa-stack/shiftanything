$ErrorActionPreference='Stop'
$App='kopia'; $Proc='KopiaUI'; $Exes=@(); $Names=@('KopiaUI'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct026-third\kopia-runner\verify_kopia_windows.exe'
$runner=Split-Path $exe
if (Test-Path $runner) { throw 'runner directory already exists' }
New-Item -ItemType Directory -Force $runner | Out-Null
Copy-Item 'C:\sq\ct026-third\src\target\x86_64-pc-windows-msvc\release\examples\verify_kopia_windows.exe' $exe
New-Item -ItemType File -Path (Join-Path $runner 'portable.txt') | Out-Null
$env:APPDATA='C:\sq\ct026-third\profile-kopia-cycle'
$env:LOCALAPPDATA='C:\sq\ct026-third\local-kopia-cycle'
$env:SHIFT_WINDOWS_MSI_RELEASES='C:\sq\ct026-third\releases'
$marker='C:\sq\ct026-third\data-kopia\synthetic.txt'
New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null
if (Test-Path $marker) { throw 'synthetic data already exists' }
'synthetic user data' | Set-Content $marker
$before=(Get-FileHash -Algorithm SHA256 $marker).Hash.ToLowerInvariant()
Set-Content -Path "$marker.sha256" -Value $before -Encoding ASCII
"DATA_SHA256_BEFORE=$before"
V detect
V install, 'v0.23.0'
V launch
Start-Sleep 40
Procs
Win
