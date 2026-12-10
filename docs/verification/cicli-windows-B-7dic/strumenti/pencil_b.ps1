$r = try { & {
 Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass -Force
 $App='pencil2d'; $Proc='pencil2d'; $Exes=@(); $Names=@('Pencil2D'); $Prefix=$null
 . C:\sq\w103\common-pencil.ps1
 Close-App
 V update, 'v0.7.2'
 V launch
 Start-Sleep 25
 Procs
 $p=Get-Process -Name pencil2d | Select-Object -First 1
 [BMove]::MoveWindow($p.MainWindowHandle,100,0,1000,700,$true) | Out-Null
 Start-Sleep 2
 Win
} 2>&1 | Out-String -Width 300 } catch { 'STEP_FAILED ' + $_.Exception.Message }
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/pencil_b' -Body ([Text.Encoding]::UTF8.GetBytes($r))
