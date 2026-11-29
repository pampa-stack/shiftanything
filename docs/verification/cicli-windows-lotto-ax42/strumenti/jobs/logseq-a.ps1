$App = 'logseq'; $Proc = 'Logseq'; $Exes = @('C:\Program Files (x86)\Logseq\Logseq.exe'); $Names = @('Logseq'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, '0.10.14'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
