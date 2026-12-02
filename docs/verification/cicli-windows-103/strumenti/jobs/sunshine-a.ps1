$App = 'sunshine'; $Proc = 'sunshine'; $Exes = @('C:\Program Files\Sunshine\sunshine.exe'); $Names = @('Sunshine'); $Prefix = $null
. C:\sq\w103\common103.ps1
V detect
V install, 'v2026.906.222525'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
