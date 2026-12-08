$r = try { & {
 Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass -Force
 $App='peazip'; $Proc='peazip'; $Exes=@("$env:LOCALAPPDATA\ShiftAnything\apps\peazip\peazip.exe"); $Names=@('PeaZip'); $Prefix=$null
 . C:\sq\w103\common-peazip.ps1
 Close-App
 V uninstall
 Check
} 2>&1 | Out-String -Width 300 } catch { 'STEP_FAILED ' + $_.Exception.Message }
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/peazip_c' -Body ([Text.Encoding]::UTF8.GetBytes($r))
