$r = try { & {
 Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass -Force
 $App='ruffle'; $Proc='ruffle'; $Exes=@(); $Names=@('Ruffle'); $Prefix=$null
 . C:\sq\w103\common-ruffle.ps1
 Close-App
 V update, 'v0.8.0'
 V launch
 Start-Sleep 25
 Procs
 $p=Get-Process -Name ruffle | Select-Object -First 1
 [BMove]::MoveWindow($p.MainWindowHandle,100,30,900,650,$true) | Out-Null
 Start-Sleep 2
 Win
} 2>&1 | Out-String -Width 300 } catch { 'STEP_FAILED ' + $_.Exception.Message }
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/ruffle_b' -Body ([Text.Encoding]::UTF8.GetBytes($r))
