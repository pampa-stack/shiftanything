$App = 'beekeeper-studio'; $Proc = 'Beekeeper Studio'; $Exes = @('C:\Program Files\Beekeeper Studio\Beekeeper Studio.exe'); $Names = @('Beekeeper Studio'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v6.3.2'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
