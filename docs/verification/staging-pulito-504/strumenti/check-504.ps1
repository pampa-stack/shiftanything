# Read-only check of #504 in VM A: the w7staging account folder and record are gone
# and no generic-* folder stays in the user's staging. Runs elevated, reads only.
$ErrorActionPreference='Stop'
# Guard: this script only runs in the disposable VM A (marker file + machine name), before anything is touched.
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\sq\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\sq\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A: this script only runs in the disposable VM A' }
'GUARD_OK vm-a ' + $env:COMPUTERNAME
$Exe='C:\sq\w7\generic@@N@@.exe'; $ExpectBuilt='@@BUILT@@'
if ((Get-FileHash 'C:\sq\w7\w7common.ps1' -Algorithm SHA256).Hash.ToLower() -ne 'c1f4824fd9e652e01bc7801f614a348ea32e90c74e0d0ceaeb82b9d5e1da9611') { throw 'COMMON_SHA_MISMATCH' }
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\w7\w7common.ps1')))
Built-From
$Folder = "$StdLocal\ShiftAnything\apps\w7staging"
$Staging = "$StdLocal\ShiftAnything\staging"
"CHECK account-folder-exists=$(Test-Path -LiteralPath $Folder)"
$rec = "$StdLocal\ShiftAnything\windows-generic.json"
"CHECK record-has-w7staging=$((Test-Path -LiteralPath $rec) -and ((Get-Content $rec -Raw) -match 'w7staging'))"
"CHECK kept-w7staging-json=$(Test-Path -LiteralPath "$StdLocal\ShiftAnything\generic-proof-w7staging.json")"
"CHECK kept-w7zip-json=$(Test-Path -LiteralPath "$StdLocal\ShiftAnything\generic-proof-w7zip.json")"
if (Test-Path -LiteralPath $Staging) {
  $items = @(Get-ChildItem -LiteralPath $Staging -Force | Sort-Object Name)
  "CHECK staging-entries=$($items.Count)"
  $items | ForEach-Object { "CHECK staging-entry $($_.Name) dir=$($_.PSIsContainer)" }
} else {
  "CHECK staging-entries=0 (no dir)"
}
"### done"
