$App = 'hula'; $Proc = 'hula'; $Exes = @('C:\Program Files\HuLa\hula.exe'); $Names = @('HuLa'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v3.0.8'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
