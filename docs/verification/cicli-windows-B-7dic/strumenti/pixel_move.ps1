$r = & {
 Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass -Force
 $App='pixelorama'; $Proc='Pixelorama'; $Exes=@(); $Names=@('Pixelorama'); $Prefix=$null
 . C:\sq\w103\common-pixel.ps1
 $p=Get-Process -Name Pixelorama | Select-Object -First 1
 [BMove]::MoveWindow($p.MainWindowHandle,100,20,1050,700,$true) | Out-Null
 Start-Sleep 4
 Win
} 2>&1 | Out-String -Width 300
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/pixel_move' -Body ([Text.Encoding]::UTF8.GetBytes($r))
