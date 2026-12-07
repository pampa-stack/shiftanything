$App='materialcraft'; $Proc='materialcraft'; $Exes=@('C:\Program Files\MaterialCraft\materialcraft.exe'); $Names=@('MaterialCraft'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText("C:\sq\ct025\common.ps1")))
V detect
V install, 'v0.4.1'
'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
Procs
Win
