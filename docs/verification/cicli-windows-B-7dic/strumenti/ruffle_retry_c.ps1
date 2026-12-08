$r = try { & {
 Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass -Force
 $App='ruffle'; $Proc='ruffle'; $Exes=@("$env:LOCALAPPDATA\ShiftAnything\apps\ruffle\ruffle.exe"); $Names=@('Ruffle'); $Prefix=$null
 . C:\sq\w103\common-ruffle.ps1
 Close-App
 V uninstall
 Check
} 2>&1 | Out-String -Width 300 } catch { 'STEP_FAILED ' + $_.Exception.Message }
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/ruffle_retry_c' -Body ([Text.Encoding]::UTF8.GetBytes($r))
