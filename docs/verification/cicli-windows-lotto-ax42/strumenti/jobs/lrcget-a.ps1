$App = 'lrcget'; $Proc = 'LRCGET'; $Exes = @('C:\Program Files\LRCGET\LRCGET.exe'); $Names = @('LRCGET'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, '2.2.1'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
