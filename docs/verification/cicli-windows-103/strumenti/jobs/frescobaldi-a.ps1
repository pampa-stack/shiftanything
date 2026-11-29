$App = 'frescobaldi'; $Proc = 'Frescobaldi'; $Exes = @('C:\Program Files\Frescobaldi\Frescobaldi.exe'); $Names = @('Frescobaldi'); $Prefix = $null
. C:\sq\w103\common103.ps1
V detect
V install, 'v4.0.6'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
