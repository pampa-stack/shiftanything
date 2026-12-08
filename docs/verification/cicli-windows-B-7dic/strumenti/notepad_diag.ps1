$r = & {
 $exe="$env:LOCALAPPDATA\ShiftAnything\apps\notepadnext\NotepadNext.exe"
 $p=Start-Process -FilePath $exe -Wait -PassThru -RedirectStandardOutput C:\sq\winb\npout.txt -RedirectStandardError C:\sq\winb\nperr.txt
 "EXIT=$($p.ExitCode)"
 Get-Content C:\sq\winb\npout.txt,C:\sq\winb\nperr.txt -ErrorAction SilentlyContinue
 Get-WinEvent -FilterHashtable @{LogName='Application'; StartTime=(Get-Date).AddMinutes(-4)} -ErrorAction SilentlyContinue | Where-Object { $_.Message -match 'NotepadNext.exe' } | Select-Object -First 2 -ExpandProperty Message
 "VCRUNTIME=$(Test-Path C:\Windows\System32\vcruntime140.dll)"
 "MSVCP=$(Test-Path C:\Windows\System32\msvcp140.dll)"
} 2>&1 | Out-String -Width 300
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/notepad_diag' -Body ([Text.Encoding]::UTF8.GetBytes($r))
