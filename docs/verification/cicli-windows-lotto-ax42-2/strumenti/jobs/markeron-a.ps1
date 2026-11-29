$App = 'markeron'; $Proc = 'markeron'; $Exes = @('C:\Program Files\MarkerOn\markeron.exe'); $Names = @('MarkerOn'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v2.35.4'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
# MarkerOn lives in the tray and shows nothing until its global shortcut (Ctrl+Shift+D) turns the annotation layer on; Space then shows its toolbar
Add-Type -AssemblyName System.Windows.Forms
[System.Windows.Forms.SendKeys]::SendWait('^+d')
Start-Sleep 3
[System.Windows.Forms.SendKeys]::SendWait(' ')
Start-Sleep 4
"### open old"; Procs
Win
