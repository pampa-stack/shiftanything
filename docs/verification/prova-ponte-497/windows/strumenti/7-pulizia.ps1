# runner-timeout-secs: 300
# Guard: this script runs only in the disposable VM A (marker file written by 0-marca-vm-a.ps1 + the machine name), before anything is downloaded or touched.
$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\sq\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\sq\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A: this script only runs in the disposable VM A' }
'GUARD_OK vm-a ' + $env:COMPUTERNAME
# Removes what this proof made in VM A: the user W7Std (only if it is the account w7common made, told by its description), its profile, C:\sq\w7. Nothing else.
$W = 'C:\sq\w7'
$u = Get-LocalUser -Name W7Std -ErrorAction SilentlyContinue
if ($u) {
  if ($u.Description -ne 'Standard user of lot W7 cycles') { throw 'NOT_OUR_USER: W7Std exists but is not the account of this proof; it is left alone' }
  # every process of W7Std (the launcher's web view children run from Program Files but belong to W7Std and keep its profile open)
  Get-CimInstance Win32_Process | Where-Object { $_.Name -ne 'System' -and (Invoke-CimMethod -InputObject $_ -MethodName GetOwner -ErrorAction SilentlyContinue).User -eq 'W7Std' } | ForEach-Object { "STOP $($_.Name) $($_.ProcessId)"; Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
  Start-Sleep 5
  Remove-LocalUser -Name W7Std
  'user W7Std removed'
}
# the profile entries of W7Std, also the ones of earlier accounts of that name (a profile folder that could not be removed makes the next account get W7Std.<machine>)
Get-CimInstance Win32_UserProfile | Where-Object { $_.LocalPath -like 'C:\Users\W7Std*' } | ForEach-Object { "PROFILE_ENTRY $($_.LocalPath)"; Remove-CimInstance -InputObject $_ -ErrorAction SilentlyContinue }
foreach ($p in @(Get-ChildItem C:\Users -Directory -Force -Filter 'W7Std*' | ForEach-Object { $_.FullName }) + 'C:\sq\w7') { for ($i = 0; $i -lt 6 -and (Test-Path -LiteralPath $p); $i++) { Remove-Item -LiteralPath $p -Recurse -Force -ErrorAction SilentlyContinue; if (Test-Path -LiteralPath $p) { Start-Sleep 5 } }; "$p exists=$(Test-Path -LiteralPath $p)" }
"W7Std user exists=$([bool](Get-LocalUser -Name W7Std -ErrorAction SilentlyContinue))"
