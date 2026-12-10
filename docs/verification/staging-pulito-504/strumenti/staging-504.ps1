# Proof of #504 in the disposable VM A: the staging folders of generic setups.
# Same-day folders always stay (the startup sweep only takes generic-* folders
# older than a day), so the proof checks the owner's own removal after install,
# refusal and removal, and the three sweep rules on backdated folders: old and
# free goes, old but in use stays, a reparse point inside stays. A folder the
# sweep skips is logged and retried at the next startup.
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
$Setup = "$W\hostile-setup.exe"
if (-not (Test-Path -LiteralPath $Setup)) {
  "HOSTILE_SETUP_MISSING: building it in the guest"
  Invoke-WebRequest "http://10.0.2.2:8765/f/w7-hostile_setup.rs" -OutFile "$W\hostile_setup.rs" -UseBasicParsing
  @"
@echo off
call C:\VSCommunity\VC\Auxiliary\Build\vcvars64.bat >nul
set "CARGO_HOME=C:\sq\cargo"
set "RUSTUP_HOME=C:\sq\rustup"
set "PATH=C:\sq\cargo\bin;%PATH%"
cd /d $W
rustc.exe -O hostile_setup.rs -o hostile-plain.exe > hostile-build.log 2>&1
exit /b %errorlevel%
"@ | Set-Content "$W\hostile-build.cmd" -Encoding ASCII
  & cmd.exe /c "$W\hostile-build.cmd" 2>&1 | Out-Null
  if ($LASTEXITCODE -ne 0) { Get-Content "$W\hostile-build.log" -Tail 20; throw 'HOSTILE_BUILD_FAILED' }
  $mark = [byte[]](0xef,0xbe,0xad,0xde) + [Text.Encoding]::ASCII.GetBytes('NullsoftInst')
  $bytes = [IO.File]::ReadAllBytes("$W\hostile-plain.exe") + $mark
  [IO.File]::WriteAllBytes($Setup, $bytes)
}
$Sha = (Get-FileHash $Setup -Algorithm SHA256).Hash.ToLower(); $Size = (Get-Item $Setup).Length
"STAND_IN_SETUP sha256=$Sha bytes=$Size"
$Probe = 'C:\ProgramData\w7probe'
New-Item -ItemType Directory -Force $Probe | Out-Null
$Folder = "$StdLocal\ShiftAnything\apps\w7staging"
$Staging = "$StdLocal\ShiftAnything\staging"
function Staging-Count {
  param([string]$label)
  if (-not (Test-Path -LiteralPath $Staging)) { "STAGING $label COUNT=0 (no dir) MINE=0"; return }
  $all = @(Get-ChildItem -LiteralPath $Staging -Force | Where-Object { $_.Name -like 'generic-*' } | Sort-Object Name)
  $mine = @($all | Where-Object { $_.Name -like 'generic-w7staging-*' -or $_.Name -like 'generic-w7zip-*' })
  "STAGING $label COUNT=$($all.Count) MINE=$($mine.Count)"
  $all | ForEach-Object { "STAGING $label ITEM $($_.Name)" }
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
# Leftovers of an earlier interrupted 504 run are mine to take back first.
$rec = "$StdLocal\ShiftAnything\windows-generic.json"
if ((Test-Path -LiteralPath $rec) -and ((Get-Content $rec -Raw) -match '"w7staging"')) { Gen 'remove w7staging W7Staging'; 'PRECLEAN_REMOVE w7staging' }
if (Test-Path -LiteralPath $Folder) { Remove-Item -LiteralPath $Folder -Recurse -Force; 'PRECLEAN_ACCOUNT_FOLDER' }
Remove-Item "$StdLocal\ShiftAnything\generic-proof-w7staging.json" -Force -ErrorAction SilentlyContinue
Remove-Item "$StdLocal\ShiftAnything\generic-proof-w7zip.json" -Force -ErrorAction SilentlyContinue
# Leftovers of my own earlier runs (an aborted job never cleans up): each by its exact path, inside my own staging.
# Inner junctions go first with rmdir (unlinks, never follows); the rest with Remove-Item.
Remove-Item -LiteralPath "$Probe\stay.txt" -Force -ErrorAction SilentlyContinue
foreach ($inner in @('generic-jprobe-1\jlink')) {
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
foreach ($mine in @(Get-ChildItem -LiteralPath $Staging -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'generic-w7staging-*' -or $_.Name -eq 'generic-jprobe-1' -or $_.Name -eq 'generic-504old-1' })) {
  Remove-Item -LiteralPath $mine.FullName -Recurse -Force
  "PRECLEAN_STAGING $($mine.Name)"
}
$stillMine = @(Get-ChildItem -LiteralPath $Staging -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'generic-w7staging-*' })
if ($stillMine.Count -ne 0) { throw "PRECLEAN_STUCK count=$($stillMine.Count)" }
if (Test-Path -LiteralPath "$Staging\generic-junction") { & cmd.exe /c rmdir "$Staging\generic-junction"; 'PRECLEAN_STAGING generic-junction' }
Remove-Item -LiteralPath "$W\junction-target" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath "$W\junction-inner-target" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath "$W\junction-probe-target" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath "$W\zip-src" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath "$W\ambiguous.zip" -Force -ErrorAction SilentlyContinue
"### pre-clean: the lock-less folder the half removal of the previous punta left (exact path, mine)"
foreach ($o in @(Get-ChildItem -LiteralPath $Staging -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'generic-w7staging-*' })) {
  $procs = @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object { $_.ExecutablePath -like ($o.FullName + '*') })
  "OLD_STAY dir=$($o.Name) procs_from_it=$($procs.Count)"
  foreach ($p in $procs) { "OLD_STAY holder pid=$($p.ProcessId) name=$($p.Name) cmd=$($p.CommandLine)" }
  try { Remove-Item -LiteralPath $o.FullName -Recurse -Force; "OLD_STAY removed" } catch { "OLD_STAY still held: $($_.Exception.Message)" }
}
Staging-Count BASELINE
"### 1 the clean setup installs"
Gen "install w7staging W7Staging nsis $Setup w7-1 $Sha $Size"
"OUTCOME install-1 => $(if ($global:LastCode -eq 0 -and $global:LastText -match 'PASS install') { 'INSTALLED' } else { 'REFUSED' })"
Staging-Count AFTER_INSTALL
$mineNow = @(Get-ChildItem -LiteralPath $Staging -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'generic-w7staging-*' -or $_.Name -like 'generic-w7zip-*' })
if ($mineNow.Count -ne 0) { throw "INSTALL_LEFT_STAGING count=$($mineNow.Count)" }
"### 2 installing again is refused (already installed)"
Gen "install w7staging W7Staging nsis $Setup w7-1 $Sha $Size"
"OUTCOME install-2 => $(if ($global:LastCode -eq 0 -and $global:LastText -match 'PASS install') { 'INSTALLED' } else { 'REFUSED' })"
Staging-Count AFTER_REFUSAL
$mineNow = @(Get-ChildItem -LiteralPath $Staging -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'generic-w7staging-*' -or $_.Name -like 'generic-w7zip-*' })
if ($mineNow.Count -ne 0) { throw "REFUSAL_LEFT_STAGING count=$($mineNow.Count)" }
"### 3 removal takes it back"
Gen 'remove w7staging W7Staging'
"OUTCOME remove => $(if ($global:LastCode -eq 0 -and $global:LastText -match 'PASS remove') { 'REMOVED' } else { 'FAILED' })"
"ACCOUNT_FOLDER_LEFT=$(Test-Path -LiteralPath $Folder)"
Staging-Count AFTER_REMOVE
$mineNow = @(Get-ChildItem -LiteralPath $Staging -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'generic-w7staging-*' -or $_.Name -like 'generic-w7zip-*' })
if ($mineNow.Count -ne 0) { throw "REMOVE_LEFT_STAGING count=$($mineNow.Count)" }
"### 3.5 backdated leftovers: an old free folder goes, an old junction is skipped but never followed"
New-Item -ItemType Directory -Force "$W\junction-target" | Out-Null
Set-Content "$W\junction-target\keep.txt" 'do not touch' -Encoding ASCII
& cmd.exe /c mklink /J "$Staging\generic-junction" "$W\junction-target" | Out-Null
"JUNCTION_LINKTYPE=$((Get-Item -LiteralPath "$Staging\generic-junction" -Force).LinkType)"
# A genuine old leftover with only free files goes in the same sweep; the junction entry is not a real folder,
# so the sweep skips it whole instead of touching it or what it points to.
New-Item -ItemType Directory -Force "$Staging\generic-504old-1" | Out-Null
Set-Content "$Staging\generic-504old-1\setup.exe" 'leftover' -Encoding ASCII
# Two days back: the sweep reads the stamp on the folder itself (for the junction path it reads the target it
# points to, so the target is what goes back).
(Get-Item -LiteralPath "$Staging\generic-504old-1").LastWriteTime = (Get-Date).AddDays(-2)
(Get-Item -LiteralPath "$W\junction-target").LastWriteTime = (Get-Date).AddDays(-2)
Gen 'sweep'
"JUNCTION_AFTER_SWEEP_LEFT=$(Test-Path -LiteralPath "$Staging\generic-junction")"
"JUNCTION_TARGET_LEFT=$(Test-Path -LiteralPath "$W\junction-target\keep.txt")"
"REAL_LEFTOVER_LEFT=$(Test-Path -LiteralPath "$Staging\generic-504old-1")"
if (-not (Test-Path -LiteralPath "$Staging\generic-junction")) { throw 'JUNCTION_TAKEN' }
if (-not (Test-Path -LiteralPath "$W\junction-target\keep.txt")) { throw 'JUNCTION_TARGET_TOUCHED' }
if (Test-Path -LiteralPath "$Staging\generic-504old-1") { throw 'REAL_LEFTOVER_STAYS' }
"### the skipped junction goes away by its exact path (mine, made by this proof)"
& cmd.exe /c rmdir "$Staging\generic-junction"
"### 4 a zip with two programs at its root is refused after it was checked"
New-Item -ItemType Directory -Force "$W\zip-src" | Out-Null
Set-Content "$W\zip-src\helper1.exe" 'MZ stand-in one' -Encoding ASCII
Set-Content "$W\zip-src\helper2.exe" 'MZ stand-in two' -Encoding ASCII
Remove-Item "$W\ambiguous.zip" -Force -ErrorAction SilentlyContinue
Compress-Archive -LiteralPath "$W\zip-src\helper1.exe", "$W\zip-src\helper2.exe" -DestinationPath "$W\ambiguous.zip"
$ZipSha = (Get-FileHash "$W\ambiguous.zip" -Algorithm SHA256).Hash.ToLower(); $ZipSize = (Get-Item "$W\ambiguous.zip").Length
"AMBIGUOUS_ZIP sha256=$ZipSha bytes=$ZipSize"
Gen "install w7zip W7Zip zip $W\ambiguous.zip w7-1 $ZipSha $ZipSize"
"OUTCOME zip => $(if ($global:LastCode -eq 0 -and $global:LastText -match 'PASS install') { 'INSTALLED' } else { 'REFUSED' })"
Staging-Count AFTER_ZIP_REFUSAL
$mineNow = @(Get-ChildItem -LiteralPath $Staging -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'generic-w7staging-*' -or $_.Name -like 'generic-w7zip-*' })
if ($mineNow.Count -ne 0) { throw "ZIP_REFUSAL_LEFT_STAGING count=$($mineNow.Count)" }
"### 5 the installer leaves an app open (a detached program that waits 200 s)"
Set-Content "$Probe\stay.txt" '200' -Encoding ASCII
Gen "install w7staging W7Staging nsis $Setup w7-1 $Sha $Size"
"OUTCOME stay => $(if ($global:LastCode -eq 0 -and $global:LastText -match 'PASS install') { 'INSTALLED' } else { 'REFUSED' })"
Staging-Count AFTER_STAY_INSTALL
$stayMine = @(Get-ChildItem -LiteralPath $Staging -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like 'generic-w7staging-*' })
if ($stayMine.Count -ne 1) { throw "STAY_FOLDER_MISSING_OR_DUPLICATED count=$($stayMine.Count)" }
"### into the live setup folder: a deletable file and a junction (both mine)"
$liveDir = (Get-ChildItem -LiteralPath $Staging -Force | Where-Object { $_.Name -like 'generic-w7staging-*' }).FullName
Set-Content "$liveDir\data.cab" 'data' -Encoding ASCII
New-Item -ItemType Directory -Force "$W\junction-inner-target" | Out-Null
Set-Content "$W\junction-inner-target\keep2.txt" 'do not touch' -Encoding ASCII
& cmd.exe /c mklink /J "$liveDir\jlink" "$W\junction-inner-target" | Out-Null
"### the sweep leaves the running setup alone while it is fresh"
Gen 'sweep'
Staging-Count AFTER_SWEEP_WHILE_RUNNING
$liveLeft = @(Get-ChildItem -LiteralPath $Staging -Force | Where-Object { $_.Name -like 'generic-w7staging-*' })
if ($liveLeft.Count -ne 1) { throw "LIVE_SETUP_FOLDER_TAKEN_OR_DUPLICATED count=$($liveLeft.Count)" }
if (-not (Test-Path -LiteralPath "$liveDir\data.cab")) { throw 'LIVE_SETUP_FILE_TAKEN' }
if ((Get-Item -LiteralPath "$liveDir\jlink" -Force -ErrorAction SilentlyContinue).LinkType -ne 'Junction') { throw 'LIVE_SETUP_JUNCTION_TOUCHED' }
if (-not (Test-Path -LiteralPath "$W\junction-inner-target\keep2.txt")) { throw 'INNER_JUNCTION_TARGET_TOUCHED' }
"### backdated but still running: the in-use rule keeps it, not the age"
(Get-Item -LiteralPath $liveDir).LastWriteTime = (Get-Date).AddDays(-2)
Gen 'sweep'
Staging-Count AFTER_SWEEP_WHILE_OLD
$liveLeft = @(Get-ChildItem -LiteralPath $Staging -Force | Where-Object { $_.Name -like 'generic-w7staging-*' })
if ($liveLeft.Count -ne 1) { throw "LIVE_SETUP_FOLDER_TAKEN_WHEN_OLD count=$($liveLeft.Count)" }
if (-not (Test-Path -LiteralPath "$liveDir\data.cab")) { throw 'LIVE_SETUP_FILE_TAKEN_WHEN_OLD' }
if ((Get-Item -LiteralPath "$liveDir\jlink" -Force -ErrorAction SilentlyContinue).LinkType -ne 'Junction') { throw 'LIVE_SETUP_JUNCTION_TOUCHED_WHEN_OLD' }
"STAY_PROCESSES_FROM_STAGING (must be mine: owner W7Std, --stay 200, image under staging):"
$stay = @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object {
  $_.CommandLine -like '*--stay 200*' -and $_.ExecutablePath -like "$Staging*" })
foreach ($s in $stay) {
  $owner = (Invoke-CimMethod -InputObject $s -MethodName GetOwner).User
  "STAY pid=$($s.ProcessId) owner=$owner path=$($s.ExecutablePath) cmd=$($s.CommandLine)"
}
$mine = @($stay | Where-Object { ((Invoke-CimMethod -InputObject $_ -MethodName GetOwner).User -eq 'W7Std') -and ($_.ExecutablePath -like "$Staging*") })
if ($mine.Count -eq 0) { 'STAY_NONE_MINE: nothing to stop (left alone)' }
foreach ($s in $mine) { Stop-Process -Id $s.ProcessId -Force; "STOPPED_MY_STAY $($s.ProcessId)" }
Start-Sleep 5
"STAY_PROCS_AFTER_STOP=" + @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object { $_.CommandLine -like '*--stay 200*' }).Count
"### stopped but the junction inside keeps the old folder: the reparse rule"
Gen 'sweep'
Staging-Count AFTER_SWEEP_WITH_JUNCTION
$leftAfterStop = @(Get-ChildItem -LiteralPath $Staging -Force | Where-Object { $_.Name -like 'generic-w7staging-*' })
if ($leftAfterStop.Count -ne 1) { throw "STAY_FOLDER_TAKEN_AFTER_STOP count=$($leftAfterStop.Count)" }
if ((Get-Item -LiteralPath "$liveDir\jlink" -Force -ErrorAction SilentlyContinue).LinkType -ne 'Junction') { throw 'LIVE_SETUP_JUNCTION_TOUCHED_AFTER_STOP' }
if (-not (Test-Path -LiteralPath "$W\junction-inner-target\keep2.txt")) { throw 'INNER_JUNCTION_TARGET_TOUCHED_AFTER_STOP' }
"### with the junction gone the old folder goes at the next sweep"
& cmd.exe /c rmdir "$liveDir\jlink"
(Get-Item -LiteralPath $liveDir).LastWriteTime = (Get-Date).AddDays(-2)
Gen 'sweep'
Staging-Count AFTER_SWEEP
$goneLeft = @(Get-ChildItem -LiteralPath $Staging -Force | Where-Object { $_.Name -like 'generic-w7staging-*' })
if ($goneLeft.Count -ne 0) {
  "RETRY_SWEEP_AFTER_30S count=$($goneLeft.Count)"
  Start-Sleep 30
  Gen 'sweep'
  Staging-Count AFTER_SWEEP_RETRY
  $goneLeft = @(Get-ChildItem -LiteralPath $Staging -Force | Where-Object { $_.Name -like 'generic-w7staging-*' })
}
if ($goneLeft.Count -ne 0) { throw "STAY_FOLDER_REMAINS count=$($goneLeft.Count)" }
if (-not (Test-Path -LiteralPath "$W\junction-inner-target\keep2.txt")) { throw 'INNER_JUNCTION_TARGET_TOUCHED_ON_RETRY' }
Remove-Item -LiteralPath "$Probe\stay.txt" -Force -ErrorAction SilentlyContinue
"### the junction targets go away (mine, made by this proof)"
if (Test-Path -LiteralPath "$Staging\generic-junction") { & cmd.exe /c rmdir "$Staging\generic-junction" }
Remove-Item -LiteralPath "$W\junction-target" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath "$W\junction-inner-target" -Recurse -Force
"JUNCTION_CLEANED=$(((-not (Test-Path -LiteralPath "$Staging\generic-junction")) -and (-not (Test-Path -LiteralPath "$W\junction-target")) -and (-not (Test-Path -LiteralPath "$W\junction-inner-target"))))"
"ACCOUNT_FOLDER_LEFT=$(Test-Path -LiteralPath $Folder)"
"### done"
