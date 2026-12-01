$App = 'owncloud-client'; $Proc = 'owncloud'; $Exes = @('C:\Program Files\ownCloud\owncloud.exe'); $Names = @('ownCloud'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v7.1.1'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
