$App = 'tabularis'; $Proc = 'tabularis'; $Exes = @('C:\Program Files\tabularis\tabularis.exe'); $Names = @('tabularis'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v0.33.1'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
