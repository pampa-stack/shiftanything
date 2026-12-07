$App='mailcraft'; $Proc='mailcraft'; $Exes=@('C:\Program Files\MailCraft\mailcraft.exe'); $Names=@('MailCraft'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText("C:\sq\ct025\common.ps1")))
Close-App
V uninstall
Check
