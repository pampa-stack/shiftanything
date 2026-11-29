$App = 'mattermost'; $Proc = 'Mattermost'; $Exes = @('C:\Program Files\Mattermost\Mattermost.exe'); $Names = @('Mattermost'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v6.3.2'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
