$App = 'dbx'; $Proc = 'dbx'; $Exes = @('C:\Program Files\DBX\dbx.exe'); $Names = @('DBX'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v0.6.75'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
