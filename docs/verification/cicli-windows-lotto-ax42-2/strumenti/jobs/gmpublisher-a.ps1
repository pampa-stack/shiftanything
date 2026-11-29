$App = 'gmpublisher'; $Proc = 'gmpublisher'; $Exes = @('C:\Program Files\gmpublisher\gmpublisher.exe'); $Names = @('gmpublisher'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, '2.12.2'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
