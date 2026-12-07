$App='duplicati'; $Proc='Duplicati.GUI.TrayIcon'; $Exes=@('C:\Program Files\Duplicati 2\Duplicati.GUI.TrayIcon.exe'); $Names=@('Duplicati'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText("C:\sq\ct025\common.ps1")))
V detect
V install, 'v2.4.1.1_stable_2026-11-25'
'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
Procs
Win
