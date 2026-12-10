$r = try { & {
 Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass -Force
 $App='pixelorama'; $Proc='Pixelorama'; $Exes=@("$env:LOCALAPPDATA\ShiftAnything\apps\pixelorama\Pixelorama.exe"); $Names=@('Pixelorama'); $Prefix=$null
 . C:\sq\w103\common-pixel.ps1
 Close-App
 V uninstall
 Check
} 2>&1 | Out-String -Width 300 } catch { 'STEP_FAILED ' + $_.Exception.Message }
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/pixel_c' -Body ([Text.Encoding]::UTF8.GetBytes($r))
