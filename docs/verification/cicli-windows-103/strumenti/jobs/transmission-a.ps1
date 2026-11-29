$App = 'transmission'; $Proc = 'transmission-qt'; $Exes = @('C:\Program Files\Transmission\transmission-qt.exe'); $Names = @(); $Prefix = 'Transmission '
. C:\sq\w103\common103.ps1
V detect
V install, '4.1.3'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
