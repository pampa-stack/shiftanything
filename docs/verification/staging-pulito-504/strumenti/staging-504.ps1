# Proof of #504 in the disposable VM A, sweep only: the launcher never removes
# anything at the end of a setup, so this proof plants staging folders directly
# and runs only the startup sweep on them. Old and free goes, fresh stays, old
# but held stays, a reparse point inside stays, a read-only file never blocks.
# Runs elevated like every VM-A job; the verifier itself runs as W7Std.
$ErrorActionPreference='Stop'
# Guard: this script only runs in the disposable VM A (marker file + machine name), before anything is touched.
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\sq\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\sq\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A: this script only runs in the disposable VM A' }
'GUARD_OK vm-a ' + $env:COMPUTERNAME
$Exe='C:\sq\w7\generic@@N@@.exe'; $ExpectBuilt='@@BUILT@@'
if ((Get-FileHash 'C:\sq\w7\w7common.ps1' -Algorithm SHA256).Hash.ToLower() -ne 'c1f4824fd9e652e01bc7801f614a348ea32e90c74e0d0ceaeb82b9d5e1da9611') { throw 'COMMON_SHA_MISMATCH' }
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\w7\w7common.ps1')))
Built-From
Std-Check
$W = 'C:\sq\w7'
$Staging = "$StdLocal\ShiftAnything\staging"
function Staging-Count {
  param([string]$label)
  if (-not (Test-Path -LiteralPath $Staging)) { "STAGING $label COUNT=0 (no dir) MINE=0"; return }
  $all = @(Get-ChildItem -LiteralPath $Staging -Force | Where-Object { $_.Name -like 'generic-*' } | Sort-Object Name)
  $mine = @($all | Where-Object { $_.Name -like 'generic-504?-*' -or $_.Name -eq 'generic-junction' })
  "STAGING $label COUNT=$($all.Count) MINE=$($mine.Count)"
  $all | ForEach-Object { "STAGING $label ITEM $($_.Name)" }
}
function Set-Old {
  param([string]$p)
  (Get-Item -LiteralPath $p).LastWriteTime = (Get-Date).AddDays(-2)
}
function Gen {
  param([string]$argline)
  $id = [guid]::NewGuid().ToString('N').Substring(0, 8); $o = "$W\out\g-504-$id.out"; $e = "$W\out\g-504-$id.err"
  $t = Get-Date
  $code = Std-Run ('set SHIFT_WINDOWS_MSI_QA=disposable-vm& "' + $Exe + '" ' + $argline + ' > "' + $o + '" 2> "' + $e + '"') 900
  $text = @(Get-Content $o, $e -ErrorAction SilentlyContinue)
  $global:LastText = ($text -join "`n"); $global:LastCode = $code
  $text | ForEach-Object { "  | $_" }
  "  EXIT=$code SECONDS=$([math]::Round(((Get-Date) - $t).TotalSeconds, 1))"
}
# Leftovers of earlier runs are mine to take back first, each by its exact path.
foreach ($inner in @('generic-504c-link\jlink', 'generic-jprobe-1\jlink', 'generic-junction')) {
  if (Test-Path -LiteralPath "$Staging\$inner") { & cmd.exe /c rmdir "$Staging\$inner" }
}
foreach ($liveDir in @(Get-ChildItem -LiteralPath $Staging -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'generic-w7staging-*' })) {
  $jl = "$($liveDir.FullName)\jlink"
  if (Test-Path -LiteralPath $jl) { & cmd.exe /c rmdir "$jl" }
}
foreach ($p in @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object { $_.CommandLine -like '*--stay 200*' -and $_.ExecutablePath -like "$Staging*" })) {
  try { $owner = (Invoke-CimMethod -InputObject $p -MethodName GetOwner).User } catch { $owner = '?' }
  if ($owner -eq 'W7Std') { Stop-Process -Id $p.ProcessId -Force; "PRECLEAN_STOPPED_STAY $($p.ProcessId)" }
}
Start-Sleep 5
foreach ($mine in @(Get-ChildItem -LiteralPath $Staging -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'generic-504?-*' -or $_.Name -eq 'generic-junction' -or $_.Name -eq 'generic-jprobe-1' -or $_.Name -like 'generic-w7staging-*' -or $_.Name -eq 'generic-504old-1' })) {
  Remove-Item -LiteralPath $mine.FullName -Recurse -Force
  "PRECLEAN_STAGING $($mine.Name)"
}
$stillMine = @(Get-ChildItem -LiteralPath $Staging -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'generic-504?-*' -or $_.Name -eq 'generic-junction' })
if ($stillMine.Count -ne 0) { throw "PRECLEAN_STUCK count=$($stillMine.Count)" }
Remove-Item -LiteralPath "$W\junction-target" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath "$W\junction-inner-target" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath "$W\junction-probe-target" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath "$W\zip-src" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath "$W\ambiguous.zip" -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath 'C:\ProgramData\w7probe\stay.txt' -Force -ErrorAction SilentlyContinue
Staging-Count BASELINE
"### fixtures: five folders plus a top-level junction (all mine, exact paths)"
$Free = "$Staging\generic-504a-free"
New-Item -ItemType Directory -Force $Free | Out-Null
Set-Content "$Free\setup.exe" 'program' -Encoding ASCII
Set-Content "$Free\data.cab" 'data' -Encoding ASCII
$ReadOnly = "$Staging\generic-504b-readonly"
New-Item -ItemType Directory -Force $ReadOnly | Out-Null
Set-Content "$ReadOnly\setup.exe" 'program' -Encoding ASCII
(Get-Item -LiteralPath "$ReadOnly\setup.exe").IsReadOnly = $true
$Link = "$Staging\generic-504c-link"
New-Item -ItemType Directory -Force $Link | Out-Null
Set-Content "$Link\gone.dat" 'gone' -Encoding ASCII
New-Item -ItemType Directory -Force "$W\junction-inner-target" | Out-Null
Set-Content "$W\junction-inner-target\keep2.txt" 'do not touch' -Encoding ASCII
& cmd.exe /c mklink /J "$Link\jlink" "$W\junction-inner-target" | Out-Null
$Held = "$Staging\generic-504d-held"
New-Item -ItemType Directory -Force $Held | Out-Null
Set-Content "$Held\setup.exe" 'program' -Encoding ASCII
$Fresh = "$Staging\generic-504e-fresh"
New-Item -ItemType Directory -Force $Fresh | Out-Null
Set-Content "$Fresh\setup.exe" 'program' -Encoding ASCII
New-Item -ItemType Directory -Force "$W\junction-target" | Out-Null
Set-Content "$W\junction-target\keep.txt" 'do not touch' -Encoding ASCII
& cmd.exe /c mklink /J "$Staging\generic-junction" "$W\junction-target" | Out-Null
"JUNCTION_LINKTYPE=$((Get-Item -LiteralPath "$Staging\generic-junction" -Force).LinkType)"
# Two days back everything but the fresh folder (the sweep reads the stamp on the folder itself; for the
# top-level junction path it reads the target it points to, so the target is what goes back).
Set-Old $Free; Set-Old $ReadOnly; Set-Old $Link; Set-Old $Held
Set-Old "$W\junction-target"
# The held file stays open with no sharing while the sweep runs, like a setup still running from its folder.
$hold = [System.IO.File]::Open("$Held\setup.exe", [System.IO.FileMode]::Open, [System.IO.FileAccess]::ReadWrite, [System.IO.FileShare]::None)
"### sweep 1: old and free goes, the rest stays"
Gen 'sweep'
Staging-Count AFTER_SWEEP_1
if (Test-Path -LiteralPath $Free) { throw 'OLD_FREE_FOLDER_STAYS' }
if (Test-Path -LiteralPath $ReadOnly) { throw 'READONLY_FOLDER_STAYS' }
if (-not (Test-Path -LiteralPath "$Link\gone.dat")) { throw 'LINK_FOLDER_TAKEN' }
if ((Get-Item -LiteralPath "$Link\jlink" -Force -ErrorAction SilentlyContinue).LinkType -ne 'Junction') { throw 'LINK_JUNCTION_TOUCHED' }
if (-not (Test-Path -LiteralPath "$W\junction-inner-target\keep2.txt")) { throw 'INNER_JUNCTION_TARGET_TOUCHED' }
if (-not (Test-Path -LiteralPath "$Held\setup.exe")) { throw 'HELD_FOLDER_TAKEN' }
if (-not (Test-Path -LiteralPath "$Fresh\setup.exe")) { throw 'FRESH_FOLDER_TAKEN' }
if (-not (Test-Path -LiteralPath "$Staging\generic-junction")) { throw 'TOP_JUNCTION_TAKEN' }
if (-not (Test-Path -LiteralPath "$W\junction-target\keep.txt")) { throw 'TOP_JUNCTION_TARGET_TOUCHED' }
"### sweep 2: the link and the hold go away, their folders go at the next sweep"
& cmd.exe /c rmdir "$Link\jlink"
Set-Old $Link
$hold.Close()
Gen 'sweep'
Staging-Count AFTER_SWEEP_2
if (Test-Path -LiteralPath $Link) { throw 'UNLINKED_FOLDER_STAYS' }
if (-not (Test-Path -LiteralPath "$W\junction-inner-target\keep2.txt")) { throw 'INNER_JUNCTION_TARGET_TOUCHED_ON_RETRY' }
if (Test-Path -LiteralPath $Held) { throw 'RELEASED_FOLDER_STAYS' }
if (-not (Test-Path -LiteralPath "$Fresh\setup.exe")) { throw 'FRESH_FOLDER_TAKEN_EARLY' }
if (-not (Test-Path -LiteralPath "$Staging\generic-junction")) { throw 'TOP_JUNCTION_TAKEN' }
"### sweep 3: the fresh folder goes once it is old"
Set-Old $Fresh
Gen 'sweep'
Staging-Count AFTER_SWEEP_3
if (Test-Path -LiteralPath $Fresh) { throw 'FRESH_FOLDER_STAYS_WHEN_OLD' }
"### the skipped top-level junction goes away by its exact path (mine, made by this proof)"
& cmd.exe /c rmdir "$Staging\generic-junction"
Remove-Item -LiteralPath "$W\junction-target" -Recurse -Force
Remove-Item -LiteralPath "$W\junction-inner-target" -Recurse -Force
"JUNCTION_CLEANED=$(((-not (Test-Path -LiteralPath "$Staging\generic-junction")) -and (-not (Test-Path -LiteralPath "$W\junction-target")) -and (-not (Test-Path -LiteralPath "$W\junction-inner-target"))))"
"### done"
