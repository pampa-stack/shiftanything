$App='materialcraft'; $Proc='materialcraft'; $Exes=@('C:\Program Files\MaterialCraft\materialcraft.exe'); $Names=@('MaterialCraft'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText("C:\sq\ct025\common.ps1")))
Close-App
V uninstall
Check
