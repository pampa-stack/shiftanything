$App='normcap'; $Proc='NormCap'; $Exes=@('C:\Program Files\NormCap\NormCap.exe'); $Names=@('NormCap'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText("C:\sq\ct025\common.ps1")))
V detect
V install, 'v0.5.9'
'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
Procs
Win
