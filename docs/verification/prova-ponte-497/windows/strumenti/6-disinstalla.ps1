# runner-timeout-secs: 600
$W='C:\sq\w7'
$Exe='x'; $ExpectBuilt='x'; $App='x'; $Proc='ShiftAnything'; $Exes=@(); $Names=@(); $Prefix=$null; $Extra=@(); $Like='x'; $ForceClose=$false; $Also=@()
. ([scriptblock]::Create([IO.File]::ReadAllText("$W\w7common.ps1")))
Std-Ensure
Get-Process ShiftAnything -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep 3
$f = 'C:\Users\W7Std\AppData\Local\ShiftAnything'
$code = Std-Run ('"' + "$f\uninstall.exe" + '" /S') 300
"UNINSTALL_EXIT=$code"
for ($i = 0; $i -lt 30 -and (Test-Path -LiteralPath "$f\ShiftAnything.exe"); $i++) { Start-Sleep 3 }
"EXE_STILL_THERE=$(Test-Path -LiteralPath "$f\ShiftAnything.exe")"
"UNINSTALL_KEYS_LEFT=" + @(Std-Uninstall-Keys | ? { $_.DisplayName -eq 'ShiftAnything' }).Count
"PROCS_LEFT=$(@(Get-Process ShiftAnything -ErrorAction SilentlyContinue).Count)"
