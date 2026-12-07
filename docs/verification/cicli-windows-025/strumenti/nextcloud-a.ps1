$App='nextcloud-desktop'; $Proc='nextcloud'; $Exes=@('C:\Program Files\Nextcloud\nextcloud.exe'); $Names=@('Nextcloud'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText("C:\sq\ct025\common.ps1")))
V detect
V install, 'v35.0.3'
'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
Procs
Win
