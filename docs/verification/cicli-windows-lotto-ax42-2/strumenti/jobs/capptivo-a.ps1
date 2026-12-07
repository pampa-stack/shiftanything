$App = 'capptivo'; $Proc = 'desktop'; $Exes = @('C:\Program Files\Capptivo\desktop.exe'); $Names = @('Capptivo'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v1.0.3'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
