$App = 'dashbeam'; $Proc = 'DashBeam'; $Exes = @('C:\Program Files\DashBeam\DashBeam.exe'); $Names = @('DashBeam'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v0.7.1'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
