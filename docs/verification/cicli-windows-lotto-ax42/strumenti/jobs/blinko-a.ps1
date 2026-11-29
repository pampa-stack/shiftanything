$App = 'blinko'; $Proc = 'Blinko'; $Exes = @('C:\Program Files\Blinko\Blinko.exe'); $Names = @('Blinko'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, '1.8.8'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
