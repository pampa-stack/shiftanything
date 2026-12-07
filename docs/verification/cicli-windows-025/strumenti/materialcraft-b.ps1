$App='materialcraft'; $Proc='materialcraft'; $Exes=@('C:\Program Files\MaterialCraft\materialcraft.exe'); $Names=@('MaterialCraft'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText("C:\sq\ct025\common.ps1")))
Close-App
V update, 'v0.5.0'
V launch
Start-Sleep 25
Procs
Win
