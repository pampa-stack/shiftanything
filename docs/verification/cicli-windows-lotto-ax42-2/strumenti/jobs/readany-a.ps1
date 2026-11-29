$App = 'readany'; $Proc = 'app'; $Exes = @('C:\Program Files\ReadAny\app.exe'); $Names = @('ReadAny'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v1.3.6'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
