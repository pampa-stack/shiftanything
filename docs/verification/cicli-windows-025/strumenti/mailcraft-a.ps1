$App='mailcraft'; $Proc='mailcraft'; $Exes=@('C:\Program Files\MailCraft\mailcraft.exe'); $Names=@('MailCraft'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText("C:\sq\ct025\common.ps1")))
V detect
V install, 'v0.15.0'
'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
Procs
Win
