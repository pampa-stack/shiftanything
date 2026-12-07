$App = 'open-dronelog'; $Proc = 'open-dronelog'; $Exes = @('C:\Program Files\Open DroneLog\open-dronelog.exe'); $Names = @('Open DroneLog'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, '3.3.3'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
