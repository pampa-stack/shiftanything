$App='normcap'; $Proc='NormCap'; $Exes=@('C:\Program Files\NormCap\NormCap.exe'); $Names=@('NormCap'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText("C:\sq\ct025\common.ps1")))
Close-App
V update, 'v0.6.0'
V launch
Start-Sleep 25
Procs
Win
