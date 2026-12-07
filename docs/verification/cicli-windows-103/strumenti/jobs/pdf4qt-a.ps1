$App = 'pdf4qt'; $Proc = 'Pdf4QtEditor'; $Exes = @('C:\Program Files (x86)\PDF4QT\Pdf4QtEditor.exe'); $Names = @('PDF4QT'); $Prefix = $null
. C:\sq\w103\common103.ps1
V detect
V install, 'v1.7.0.0'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
