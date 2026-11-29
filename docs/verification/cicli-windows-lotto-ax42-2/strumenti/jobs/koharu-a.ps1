$App = 'koharu'; $Proc = 'koharu'; $Exes = @('C:\Program Files\koharu\koharu.exe'); $Names = @('koharu'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, '0.102.1'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
