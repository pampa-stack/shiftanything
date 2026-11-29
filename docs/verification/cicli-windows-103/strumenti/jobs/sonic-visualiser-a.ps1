$App = 'sonic-visualiser'; $Proc = 'Sonic Visualiser'; $Exes = @('C:\Program Files\Sonic Visualiser\Sonic Visualiser.exe'); $Names = @('Sonic Visualiser'); $Prefix = $null
. C:\sq\w103\common103.ps1
V detect
V install, 'sv_v5.2'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
