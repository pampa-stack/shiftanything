$App = 'ferrite'; $Proc = 'ferrite'; $Exes = @('C:\Program Files\Ferrite\ferrite.exe'); $Names = @('Ferrite'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v0.3.0'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
