$App = 'frpc-desktop'; $Proc = 'frpc-desktop'; $Exes = @('C:\Program Files\Frpc-Desktop\frpc-desktop.exe'); $Names = @('Frpc-Desktop'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v2.0.2'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
