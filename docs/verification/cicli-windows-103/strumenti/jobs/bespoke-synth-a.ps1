$App = 'bespoke-synth'; $Proc = 'BespokeSynth'; $Exes = @('C:\Program Files\BespokeSynth\BespokeSynth.exe'); $Names = @('Bespoke Synth'); $Prefix = $null
. C:\sq\w103\common103.ps1
V detect
V install, 'v1.2.1'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
