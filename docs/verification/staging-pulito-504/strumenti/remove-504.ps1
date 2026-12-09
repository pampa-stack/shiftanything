# Takes back the #504 proof install in VM A (w7staging) and shows the staging is empty after.
# Runs elevated like every VM-A job; the verifier itself runs as W7Std.
$ErrorActionPreference='Stop'
# Guard: this script only runs in the disposable VM A (marker file + machine name), before anything is touched.
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\sq\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\sq\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A: this script only runs in the disposable VM A' }
'GUARD_OK vm-a ' + $env:COMPUTERNAME
$Exe='C:\sq\w7\generic@@N@@.exe'; $ExpectBuilt='@@BUILT@@'
if ((Get-FileHash 'C:\sq\w7\w7common.ps1' -Algorithm SHA256).Hash.ToLower() -ne 'c1f4824fd9e652e01bc7801f614a348ea32e90c74e0d0ceaeb82b9d5e1da9611') { throw 'COMMON_SHA_MISMATCH' }
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\w7\w7common.ps1')))
Built-From
$W = 'C:\sq\w7'
function Gen {
  param([string]$argline)
  $id = [guid]::NewGuid().ToString('N').Substring(0, 8); $o = "$W\out\g-504r-$id.out"; $e = "$W\out\g-504r-$id.err"
  $t = Get-Date
  $code = Std-Run ('set SHIFT_WINDOWS_MSI_QA=disposable-vm& "' + $Exe + '" ' + $argline + ' > "' + $o + '" 2> "' + $e + '"') 900
  $text = @(Get-Content $o, $e -ErrorAction SilentlyContinue)
  $global:LastText = ($text -join "`n"); $global:LastCode = $code
  $text | ForEach-Object { "  | $_" }
  "  EXIT=$code SECONDS=$([math]::Round(((Get-Date) - $t).TotalSeconds, 1))"
}
$Folder = "$StdLocal\ShiftAnything\apps\w7staging"
$Staging = "$StdLocal\ShiftAnything\staging"
Gen 'remove w7staging W7Staging'
"OUTCOME remove => $(if ($global:LastCode -eq 0) { 'REMOVED' } else { 'FAILED' })"
Remove-Item "$StdLocal\ShiftAnything\generic-proof-w7staging.json" -Force -ErrorAction SilentlyContinue
"### the next startup retries the folder the open file kept"
Gen 'sweep'
"CHECK account-folder-exists=$(Test-Path -LiteralPath $Folder)"
$rec = "$StdLocal\ShiftAnything\windows-generic.json"
"CHECK record-has-w7staging=$((Test-Path -LiteralPath $rec) -and ((Get-Content $rec -Raw) -match 'w7staging'))"
$items = @(Get-ChildItem -LiteralPath $Staging -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'generic-*' })
"CHECK staging-generic-count=$($items.Count)"
$items | ForEach-Object { "CHECK staging-entry $($_.Name)" }
"### done"
