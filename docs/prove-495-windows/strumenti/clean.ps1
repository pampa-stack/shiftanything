# runner-timeout-secs: 300
Get-Process -Name launcherI, launcherII -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 3
Get-Process | ? { $_.Name -match 'msedgewebview2' -and $_.StartInfo.UserName -match 'P495Std' } | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep 2
Remove-LocalUser -Name P495Std -ErrorAction SilentlyContinue
Get-CimInstance Win32_UserProfile | ? { $_.LocalPath -eq 'C:\Users\P495Std' } | Remove-CimInstance -ErrorAction SilentlyContinue
Remove-Item 'C:\sq\p495' -Recurse -Force -ErrorAction SilentlyContinue
"USER_LEFT=$([bool](Get-LocalUser -Name P495Std -ErrorAction SilentlyContinue)) PROFILE_LEFT=$(Test-Path 'C:\Users\P495Std') DIR_LEFT=$(Test-Path 'C:\sq\p495')"
