$App='duplicati'; $Proc='Duplicati.GUI.TrayIcon'; $Exes=@('C:\Program Files\Duplicati 2\Duplicati.GUI.TrayIcon.exe'); $Names=@('Duplicati'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText("C:\sq\ct025\common.ps1")))
Close-App
V uninstall
Check
