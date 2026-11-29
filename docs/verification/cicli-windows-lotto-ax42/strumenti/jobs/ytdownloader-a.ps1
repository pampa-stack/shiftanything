$App = 'ytdownloader'; $Proc = 'YTDownloader'; $Exes = @('C:\Program Files\ytdownloader\YTDownloader.exe'); $Names = @('YTDownloader'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v4.1.0'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
