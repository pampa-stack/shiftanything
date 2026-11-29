$App = 'ksnip'; $Proc = 'ksnip'; $Exes = @('C:\Program Files\ksnip\ksnip.exe'); $Names = @('ksnip'); $Prefix = $null
. C:\sq\w103\common103.ps1
V detect
V install, 'v1.10.0'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
