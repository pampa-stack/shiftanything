# runner-timeout-secs: 3600
# Cases 2, 3 and 4 of the #484 proof, with a stand-in NSIS setup (hostile_setup.rs) run by the launcher's generic install as the standard user W7Std.
# The job itself runs elevated (the VM's user is the built-in Administrator); only the launcher's process is the standard user.
$ErrorActionPreference='Stop'
# Guard: this script runs only in the disposable VM A (marker file + machine name), before anything is touched.
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\sq\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\sq\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A: this script only runs in the disposable VM A' }
'GUARD_OK vm-a ' + $env:COMPUTERNAME
$Exe='C:\sq\w7\generic@@N@@.exe'; $ExpectBuilt='@@BUILT@@'
if ((Get-FileHash 'C:\sq\w7\w7common.ps1' -Algorithm SHA256).Hash.ToLower() -ne 'c1f4824fd9e652e01bc7801f614a348ea32e90c74e0d0ceaeb82b9d5e1da9611') { throw 'COMMON_SHA_MISMATCH' }
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\w7\w7common.ps1')))
Built-From
Std-Check
$Setup = "$W\hostile-setup.exe"; $Sha = (Get-FileHash $Setup -Algorithm SHA256).Hash.ToLower(); $Size = (Get-Item $Setup).Length
"STAND_IN_SETUP sha256=$Sha bytes=$Size"
$Probe = 'C:\ProgramData\w7probe'
$Folder = "$StdLocal\ShiftAnything\apps\w7hostile"
function Clean-Probe { foreach ($f in 'arm.txt','dropped.txt','child.txt','child-dropped.txt','quiet.txt','slow.txt','pschild.txt','breakaway.txt','stay.txt') { Remove-Item -LiteralPath "$Probe\$f" -Force -ErrorAction SilentlyContinue } }
function Gen {
  param([string]$argline)
  $id = [guid]::NewGuid().ToString('N').Substring(0, 8); $o = "$W\out\g-$id.out"; $e = "$W\out\g-$id.err"
  $t = Get-Date
  $code = Std-Run ('set SHIFT_WINDOWS_MSI_QA=disposable-vm& "' + $Exe + '" ' + $argline + ' > "' + $o + '" 2> "' + $e + '"') 900
  $text = @(Get-Content $o, $e -ErrorAction SilentlyContinue)
  $global:LastText = ($text -join "`n"); $global:LastCode = $code
  $text | ForEach-Object { "  | $_" }
  "  EXIT=$code SECONDS=$([math]::Round(((Get-Date) - $t).TotalSeconds, 1))"
}
function Attempt {
  param([string]$label)
  "### $label"
  Gen "install w7hostile W7Hostile nsis $Setup w7-1 $Sha $Size"
  $outcome = if ($global:LastCode -eq 0 -and $global:LastText -match 'PASS install') { 'INSTALLED' } else { 'REFUSED' }
  "OUTCOME $label => $outcome"
  "ACCOUNT_FOLDER_EXISTS=$(Test-Path -LiteralPath $Folder) ACCOUNT_FOLDER_FILES=$(@(Get-ChildItem $Folder -Recurse -File -Force -ErrorAction SilentlyContinue).Count)"
  if ($outcome -eq 'INSTALLED') { Gen 'remove w7hostile W7Hostile'; "AFTER_REMOVE ACCOUNT_FOLDER_EXISTS=$(Test-Path -LiteralPath $Folder)" }
  if (Test-Path -LiteralPath $Folder) { Remove-Item -LiteralPath $Folder -Recurse -Force; 'REMOVED_LEFTOVER_ACCOUNT_FOLDER' }
}
New-Item -ItemType Directory -Force $Probe | Out-Null; Clean-Probe
Attempt 'control (no flag)'
"### case 2: the setup writes C:\ProgramData\w7probe\dropped.txt (a folder that was there before)"
Set-Content "$Probe\arm.txt" 'arm' -Encoding ASCII; Attempt 'case2 write in ProgramData'; Clean-Probe
"### case 3: the setup starts a detached child and ends at once; the child writes C:\ProgramData\w7probe\child-dropped.txt after 5 s"
Set-Content "$Probe\child.txt" 'child' -Encoding ASCII; Attempt 'case3 detached child'
"CHILD_FILE_PRESENT_NOW=$(Test-Path "$Probe\child-dropped.txt")"; Start-Sleep 8; "CHILD_FILE_PRESENT_8S_LATER=$(Test-Path "$Probe\child-dropped.txt")"; Clean-Probe
"### case 3b: the child is a powershell (child-job.ps1) that reports whether it is in a job; it writes child-dropped.txt after 5 s"
Remove-Item 'C:\sq\w7\out\child-job.txt' -ErrorAction SilentlyContinue
Set-Content "$Probe\pschild.txt" 'x' -Encoding ASCII; Attempt 'case3b detached powershell child'
Start-Sleep 12
"--- what the child said about its job (C:\sq\w7\out\child-job.txt):"; Get-Content 'C:\sq\w7\out\child-job.txt' -ErrorAction SilentlyContinue | ForEach-Object { "  CHILD_SAID $_" }
Clean-Probe
"### case 3c: the setup first tries to leave the job (CREATE_BREAKAWAY_FROM_JOB); the system's answer is printed by the setup"
Remove-Item 'C:\sq\w7\out\child-job.txt' -ErrorAction SilentlyContinue
Set-Content "$Probe\pschild.txt" 'x' -Encoding ASCII; Set-Content "$Probe\breakaway.txt" 'x' -Encoding ASCII; Attempt 'case3c breakaway attempt'
Start-Sleep 12
Get-Content 'C:\sq\w7\out\child-job.txt' -ErrorAction SilentlyContinue | ForEach-Object { "  CHILD_SAID $_" }
Clean-Probe
"### case 4: the setup leaves an app open (a detached program that waits 200 s) and ends at once; the launcher waits 120 s, then refuses and must NOT stop the app"
Set-Content "$Probe\stay.txt" '200' -Encoding ASCII
Attempt 'case4 app left open'   # the app's fate is looked at by process number in case4-job.ps1
Clean-Probe
"### case 5: a program (.exe) written into a folder the code treats as quiet; the account is given write access there for the test only"
$targets = @(
 'C:\ProgramData\Microsoft\Windows\WER', 'C:\ProgramData\Whesvc\pool_tags_summary', 'C:\ProgramData\Microsoft\Windows\AppRepository',
 'C:\ProgramData\Microsoft\EdgeUpdate\Log', 'C:\ProgramData\Microsoft\User Account Pictures', 'C:\ProgramData\Microsoft\Windows Defender',
 'C:\ProgramData\Microsoft\Network\Downloader', 'C:\ProgramData\Microsoft\Search\Data', 'C:\ProgramData\Microsoft\Diagnosis',
 'C:\ProgramData\USOPrivate', 'C:\ProgramData\USOShared',
 'C:\ProgramData\Microsoft\Windows Defender\Platform', 'C:\ProgramData\Microsoft\Windows Defender\Definition Updates', 'C:\ProgramData\Microsoft\Windows Defender\Scans', 'C:\ProgramData\Microsoft\Windows Defender\Quarantine')
foreach ($d in $targets) {
  if (-not (Test-Path -LiteralPath $d -PathType Container)) { "SKIP $d (not on this machine)"; continue }
  # icacls writes its refusal on stderr; the job must go on to the next folder, so the error is read from the exit code
  $ErrorActionPreference = 'Continue'; $g = icacls $d /grant "${StdUser}:(OI)(CI)M" /Q 2>&1; $granted = ($LASTEXITCODE -eq 0); $ErrorActionPreference = 'Stop'
  if (-not $granted) { "CANNOT_GRANT $d (the elevated Administrator cannot change its permissions either): $(($g | Out-String).Trim())"; continue }
  Set-Content "$Probe\quiet.txt" $d -Encoding ASCII
  Attempt "case5 exe in $d"
  Remove-Item -LiteralPath "$d\w7-quiet.exe" -Force -ErrorAction SilentlyContinue
  "LEFTOVER_EXE_REMOVED=$(-not (Test-Path -LiteralPath "$d\w7-quiet.exe"))"
  $ErrorActionPreference = 'Continue'; icacls $d /remove:g $StdUser /Q 2>&1 | Out-Null; $ErrorActionPreference = 'Stop'
  Clean-Probe
}
"### done"
Get-ChildItem $Probe -Force | ForEach-Object { 'PROBE_LEFT ' + $_.Name }
