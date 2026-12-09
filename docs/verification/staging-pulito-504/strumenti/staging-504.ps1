# Proof of #504 in the disposable VM A: after every outcome of a generic setup
# (installed, refused, removed, app left open) no generic-* folder of that setup
# stays in the user's ShiftAnything\staging. A folder that cannot go (a file is
# still open) is taken at the next startup (the sweep phase).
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
"### 2 installing again is refused (already installed)"
Gen "install w7staging W7Staging nsis $Setup w7-1 $Sha $Size"
"OUTCOME install-2 => $(if ($global:LastCode -eq 0 -and $global:LastText -match 'PASS install') { 'INSTALLED' } else { 'REFUSED' })"
Staging-Count AFTER_REFUSAL
"### 3 removal takes it back"
Gen 'remove w7staging W7Staging'
"OUTCOME remove => $(if ($global:LastCode -eq 0 -and $global:LastText -match 'PASS remove') { 'REMOVED' } else { 'FAILED' })"
"ACCOUNT_FOLDER_LEFT=$(Test-Path -LiteralPath $Folder)"
Staging-Count AFTER_REMOVE
"### 3.5 a junction inside staging is not followed by the sweep"
New-Item -ItemType Directory -Force "$W\junction-target" | Out-Null
Set-Content "$W\junction-target\keep.txt" 'do not touch' -Encoding ASCII
& cmd.exe /c mklink /J "$Staging\generic-junction" "$W\junction-target" | Out-Null
"JUNCTION_LINKTYPE=$((Get-Item -LiteralPath "$Staging\generic-junction" -Force).LinkType)"
# A genuine leftover with a free lock goes in the same sweep; the junction must stay.
New-Item -ItemType Directory -Force "$Staging\generic-504old-1" | Out-Null
Set-Content "$Staging\generic-504old-1\lock" '' -Encoding ASCII
Set-Content "$Staging\generic-504old-1\setup.exe" 'leftover' -Encoding ASCII
Gen 'sweep'
"JUNCTION_AFTER_SWEEP_LINKTYPE=$((Get-Item -LiteralPath "$Staging\generic-junction" -Force -ErrorAction SilentlyContinue).LinkType)"
"JUNCTION_TARGET_LEFT=$(Test-Path -LiteralPath "$W\junction-target\keep.txt")"
"JUNCTION_DIR_LEFT=$(Test-Path -LiteralPath "$Staging\generic-junction")"
"REAL_LEFTOVER_LEFT=$(Test-Path -LiteralPath "$Staging\generic-504old-1")"
if ((Get-Item -LiteralPath "$Staging\generic-junction" -Force -ErrorAction SilentlyContinue).LinkType -ne 'Junction') { throw 'JUNCTION_GONE_OR_CHANGED' }
if (-not (Test-Path -LiteralPath "$W\junction-target\keep.txt")) { throw 'JUNCTION_TARGET_TOUCHED' }
if (Test-Path -LiteralPath "$Staging\generic-504old-1") { throw 'REAL_LEFTOVER_STAYS' }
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
"### 5 the installer leaves an app open (a detached program that waits 200 s)"
Set-Content "$Probe\stay.txt" '200' -Encoding ASCII
Gen "install w7staging W7Staging nsis $Setup w7-1 $Sha $Size"
"OUTCOME stay => $(if ($global:LastCode -eq 0 -and $global:LastText -match 'PASS install') { 'INSTALLED' } else { 'REFUSED' })"
Staging-Count AFTER_STAY_INSTALL
"### into the live setup folder: a deletable file and a junction (both mine)"
$liveDir = (Get-ChildItem -LiteralPath $Staging -Force | Where-Object { $_.Name -like 'generic-w7staging-*' }).FullName
Set-Content "$liveDir\data.cab" 'data' -Encoding ASCII
New-Item -ItemType Directory -Force "$W\junction-inner-target" | Out-Null
Set-Content "$W\junction-inner-target\keep2.txt" 'do not touch' -Encoding ASCII
& cmd.exe /c mklink /J "$liveDir\jlink" "$W\junction-inner-target" | Out-Null
"### the sweep leaves the running setup alone, at any age"
Gen 'sweep'
Staging-Count AFTER_SWEEP_WHILE_RUNNING
$liveLeft = @(Get-ChildItem -LiteralPath $Staging -Force | Where-Object { $_.Name -like 'generic-w7staging-*' })
if ($liveLeft.Count -ne 1) { throw "LIVE_SETUP_FOLDER_TAKEN_OR_DUPLICATED count=$($liveLeft.Count)" }
if (-not (Test-Path -LiteralPath "$liveDir\data.cab")) { throw 'LIVE_SETUP_FILE_TAKEN' }
if ((Get-Item -LiteralPath "$liveDir\jlink" -Force -ErrorAction SilentlyContinue).LinkType -ne 'Junction') { throw 'LIVE_SETUP_JUNCTION_TOUCHED' }
if (-not (Test-Path -LiteralPath "$W\junction-inner-target\keep2.txt")) { throw 'INNER_JUNCTION_TARGET_TOUCHED' }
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
"### the next startup takes the folder the open file kept"
Gen 'sweep'
Staging-Count AFTER_SWEEP
$goneLeft = @(Get-ChildItem -LiteralPath $Staging -Force | Where-Object { $_.Name -like 'generic-w7staging-*' })
if ($goneLeft.Count -ne 0) { throw "STAY_FOLDER_REMAINS count=$($goneLeft.Count)" }
if (-not (Test-Path -LiteralPath "$W\junction-inner-target\keep2.txt")) { throw 'INNER_JUNCTION_TARGET_TOUCHED_ON_RETRY' }
Remove-Item -LiteralPath "$Probe\stay.txt" -Force -ErrorAction SilentlyContinue
"### the junctions go away with their targets (mine, made by this proof)"
& cmd.exe /c rmdir "$Staging\generic-junction"
Remove-Item -LiteralPath "$W\junction-target" -Recurse -Force
Remove-Item -LiteralPath "$W\junction-inner-target" -Recurse -Force
"JUNCTION_CLEANED=$(((-not (Test-Path -LiteralPath "$Staging\generic-junction")) -and (-not (Test-Path -LiteralPath "$W\junction-target")) -and (-not (Test-Path -LiteralPath "$W\junction-inner-target"))))"
"ACCOUNT_FOLDER_LEFT=$(Test-Path -LiteralPath $Folder)"
"### done"
