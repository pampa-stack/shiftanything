$App = 'rocketchat'; $Proc = 'Rocket.Chat'; $Exes = @('C:\Program Files\Rocket.Chat\Rocket.Chat.exe'); $Names = @('Rocket.Chat'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, '4.19.3'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
