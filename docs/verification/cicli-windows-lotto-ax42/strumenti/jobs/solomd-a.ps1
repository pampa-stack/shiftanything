$App = 'solomd'; $Proc = 'SoloMD'; $Exes = @('C:\Program Files\SoloMD\SoloMD.exe'); $Names = @('SoloMD'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v5.4.5'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
