$r = try { & {
 Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass -Force
 $App='shotcut'; $Proc='shotcut'; $Exes=@(); $Names=@('Shotcut'); $Prefix=$null
 . C:\sq\w103\common-shotcut.ps1
 Close-App
 V update, 'v26.11.15'
 V launch
 Start-Sleep 40
 Procs
 Win
} 2>&1 | Out-String -Width 300 } catch { 'STEP_FAILED ' + $_.Exception.Message }
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/shotcut_b' -Body ([Text.Encoding]::UTF8.GetBytes($r))
