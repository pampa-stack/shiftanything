$r = & {
 Add-Type 'using System; using System.Runtime.InteropServices; public static class BMove { [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int hgt,bool repaint); }'
 Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass -Force
 $App='pencil2d'; $Proc='pencil2d'; $Exes=@(); $Names=@('Pencil2D'); $Prefix=$null
 . C:\sq\w103\common-pencil.ps1
 $p=Get-Process -Name pencil2d | Select-Object -First 1
 [BMove]::MoveWindow($p.MainWindowHandle,100,0,1000,700,$true) | Out-Null
 Start-Sleep 2
 Win
} 2>&1 | Out-String -Width 300
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/pencil_move' -Body ([Text.Encoding]::UTF8.GetBytes($r))
