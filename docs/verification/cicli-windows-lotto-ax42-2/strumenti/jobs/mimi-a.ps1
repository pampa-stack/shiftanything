$App = 'mimi'; $Proc = 'mimi'; $Exes = @('C:\Program Files\mimi\mimi.exe'); $Names = @('mimi'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v1.7.10'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
