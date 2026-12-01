$App = 'markflowy'; $Proc = 'markflowy'; $Exes = @('C:\Program Files\MarkFlowy\markflowy.exe'); $Names = @('MarkFlowy'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v1.4.0'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
