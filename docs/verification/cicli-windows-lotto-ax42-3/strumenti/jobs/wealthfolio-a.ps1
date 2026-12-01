$App = 'wealthfolio'; $Proc = 'Wealthfolio'; $Exes = @('C:\Program Files\Wealthfolio\Wealthfolio.exe'); $Names = @('Wealthfolio'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v3.13.0'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
