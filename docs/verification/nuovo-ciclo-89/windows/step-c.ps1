Close-App
V uninstall
"### check"
if ((Get-Content $marker) -eq 'synthetic user data') { "MARKER_PRESERVED $marker" } else { 'MARKER_CHANGED' }
"EXE_PRESENT=$(Test-Path 'C:\Program Files\ArtCraft\GridCraft\gridcraft.exe')"
$keys = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
"UNINSTALL_ENTRIES_AT_PATH=$(@(Get-ItemProperty $keys -ErrorAction SilentlyContinue | Where-Object { "$($_.InstallLocation)$($_.DisplayIcon)" -like '*ArtCraft\GridCraft*' -or $_.DisplayName -eq 'GridCraft' }).Count)"
Remove-Item -Recurse -Force (Split-Path $marker)
