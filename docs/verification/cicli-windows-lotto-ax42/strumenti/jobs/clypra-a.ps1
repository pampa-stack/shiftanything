$App = 'clypra'; $Proc = 'clypra'; $Exes = @('C:\Program Files\Clypra\clypra.exe'); $Names = @('Clypra'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v1.7.3'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
