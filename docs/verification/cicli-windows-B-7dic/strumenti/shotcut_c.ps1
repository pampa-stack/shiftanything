$r = try { & {
 Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass -Force
 $App='shotcut'; $Proc='shotcut'; $Exes=@("$env:LOCALAPPDATA\ShiftAnything\apps\shotcut\shotcut.exe"); $Names=@('Shotcut'); $Prefix=$null
 . C:\sq\w103\common-shotcut.ps1
 Close-App
 V uninstall
 Check
} 2>&1 | Out-String -Width 300 } catch { 'STEP_FAILED ' + $_.Exception.Message }
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/shotcut_c' -Body ([Text.Encoding]::UTF8.GetBytes($r))
