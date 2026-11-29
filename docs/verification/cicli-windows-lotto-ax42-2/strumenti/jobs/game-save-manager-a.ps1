$App = 'game-save-manager'; $Proc = 'rgsm'; $Exes = @('C:\Program Files\RGSM\rgsm.exe'); $Names = @('RGSM'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v1.6.0'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
