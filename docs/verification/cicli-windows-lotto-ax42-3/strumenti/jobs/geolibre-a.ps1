$App = 'geolibre'; $Proc = 'geolibre-desktop'; $Exes = @('C:\Program Files\GeoLibre Desktop\geolibre-desktop.exe'); $Names = @('GeoLibre Desktop'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v3.10.1'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
