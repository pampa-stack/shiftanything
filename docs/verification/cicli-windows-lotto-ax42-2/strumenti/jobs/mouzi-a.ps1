$App = 'mouzi'; $Proc = 'mouzi'; $Exes = @('C:\Program Files\Mouzi\mouzi.exe'); $Names = @('Mouzi'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v0.2.0'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
# the app shows its settings window only on a first start: take its configuration away before each open
Remove-Item -Recurse -Force "$env:APPDATA\mouzi", "$env:LOCALAPPDATA\cc.mouzi.app" -ErrorAction SilentlyContinue
V launch
Start-Sleep 25
"### open old"; Procs
Win
