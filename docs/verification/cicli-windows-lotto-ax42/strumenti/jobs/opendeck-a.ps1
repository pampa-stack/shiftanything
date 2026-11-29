$App = 'opendeck'; $Proc = 'opendeck'; $Exes = @('C:\Program Files\OpenDeck\opendeck.exe'); $Names = @('OpenDeck'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v2.14.2'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
