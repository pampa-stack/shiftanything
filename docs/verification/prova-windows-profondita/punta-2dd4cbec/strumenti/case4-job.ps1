# runner-timeout-secs: 3600
# Case 4 alone of the #484 proof (the app the installer leaves open), looked at by process number, with a stand-in NSIS setup (hostile_setup.rs) run by the launcher's generic install as the standard user W7Std.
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
Clean-Probe
Set-Content "$Probe\stay.txt" '200' -Encoding ASCII
"### case 4: the setup leaves an app open (a detached program that waits 200 s) and ends at once; the launcher waits 120 s, then refuses and must NOT stop the app"
Attempt 'case4 app left open'
$m = [regex]::Match($global:LastText, 'stays 200 s: (\d+)'); $pidApp = if ($m.Success) { [int]$m.Groups[1].Value } else { 0 }
"APP_PID_FROM_THE_SETUP=$pidApp"
$app = Get-CimInstance Win32_Process -Filter "ProcessId=$pidApp" -ErrorAction SilentlyContinue
if ($app) {
  $owner = (Invoke-CimMethod -InputObject $app -MethodName GetOwner).User
  "APP_LEFT_RUNNING_AFTER_REFUSAL=True name=$($app.Name) owner=$owner path=$($app.ExecutablePath) commandline=$($app.CommandLine)"
  "APP_PARENT_ALIVE=$([bool](Get-Process -Id $app.ParentProcessId -ErrorAction SilentlyContinue))"
  if ($owner -eq 'W7Std' -and $app.CommandLine -match '--stay 200') { "STOPPING_MY_OWN_TEST_APP $pidApp"; Stop-Process -Id $pidApp -Force } else { 'NOT_MINE: left alone' }
} else { 'APP_LEFT_RUNNING_AFTER_REFUSAL=False (the process is gone: it was stopped or it ended)' }
Clean-Probe
"### done"
