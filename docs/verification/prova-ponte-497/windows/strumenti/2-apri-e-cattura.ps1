# runner-timeout-secs: 300
$ErrorActionPreference='Stop'; $ProgressPreference='SilentlyContinue'
$W='C:\sq\w7'
$Exe='x'; $ExpectBuilt='x'; $App='x'; $Proc='ShiftAnything'; $Exes=@(); $Names=@(); $Prefix=$null; $Extra=@(); $Like='x'; $ForceClose=$false; $Also=@()
. ([scriptblock]::Create([IO.File]::ReadAllText("$W\w7common.ps1")))
Std-Ensure
$exe = "$StdLocal\ShiftAnything\ShiftAnything.exe"
$p = Start-Process -FilePath $exe -Credential $global:W7Cred -LoadUserProfile -WorkingDirectory "$StdLocal\ShiftAnything" -PassThru
"LAUNCHED pid=$($p.Id) at $(Get-Date -Format o)"
Start-Sleep 25
Get-Process -Name ShiftAnything -ErrorAction SilentlyContinue | % { "PROC $($_.Id) $($_.MainWindowTitle) v=$($_.MainModule.FileVersionInfo.FileVersion) user-session=$($_.SessionId)" }
Win
Shot 'p497-a.png'
