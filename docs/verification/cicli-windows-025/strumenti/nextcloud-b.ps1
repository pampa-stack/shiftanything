$App='nextcloud-desktop'; $Proc='nextcloud'; $Exes=@('C:\Program Files\Nextcloud\nextcloud.exe'); $Names=@('Nextcloud'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText("C:\sq\ct025\common.ps1")))
Close-App
V update, 'v35.0.5'
V launch
Start-Sleep 25
Procs
Win
