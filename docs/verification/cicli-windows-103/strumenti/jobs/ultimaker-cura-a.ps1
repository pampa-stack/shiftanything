$App = 'ultimaker-cura'; $Proc = 'UltiMaker-Cura'; $Exes = @('C:\Program Files\UltiMaker Cura 5.13.0\UltiMaker-Cura.exe', 'C:\Program Files\UltiMaker Cura 5.14.0\UltiMaker-Cura.exe'); $Names = @('UltiMaker Cura'); $Prefix = $null
. C:\sq\w103\common103.ps1
V detect
V install, '5.13.0'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
