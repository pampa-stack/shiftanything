$App = 'lapce'; $Proc = 'lapce'; $Exes = @('C:\Program Files\Lapce\lapce.exe'); $Names = @('Lapce'); $Prefix = $null
. C:\sq\w103\common103.ps1
V detect
V install, 'v0.4.5'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
