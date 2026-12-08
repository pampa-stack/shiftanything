$r = try { & {
 Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass -Force
 $App='notepadnext'; $Proc='NotepadNext'; $Exes=@("$env:LOCALAPPDATA\ShiftAnything\apps\notepadnext\NotepadNext.exe"); $Names=@('NotepadNext'); $Prefix=$null
 . C:\sq\w103\common-notepad.ps1
 Close-App
 V uninstall
 Check
} 2>&1 | Out-String -Width 300 } catch { 'STEP_FAILED ' + $_.Exception.Message }
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/notepad_c' -Body ([Text.Encoding]::UTF8.GetBytes($r))
