$App = 'prism'; $Proc = 'prism'; $Exes = @('C:\Program Files\Prism\prism.exe'); $Names = @('Prism'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v1.2.12'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
