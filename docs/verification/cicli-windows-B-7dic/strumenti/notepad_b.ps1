$r = try { & {
 Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass -Force
 $App='notepadnext'; $Proc='NotepadNext'; $Exes=@(); $Names=@('NotepadNext'); $Prefix=$null
 . C:\sq\w103\common-notepad.ps1
 Close-App
 V update, 'v0.15'
 V launch
 Start-Sleep 25
 Procs
 Win
} 2>&1 | Out-String -Width 300 } catch { 'STEP_FAILED ' + $_.Exception.Message }
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/notepad_b' -Body ([Text.Encoding]::UTF8.GetBytes($r))
