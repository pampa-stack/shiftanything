$App = 'linux-command-library'; $Proc = 'LinuxCommandLibrary'; $Exes = @('C:\Program Files\LinuxCommandLibrary\LinuxCommandLibrary.exe'); $Names = @('LinuxCommandLibrary'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v4.9.1'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
