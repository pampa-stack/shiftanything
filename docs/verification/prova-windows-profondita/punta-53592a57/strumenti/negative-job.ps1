# The negative case of #484: a stand-in setup (hostile_setup.rs, with the NSIS mark) that, when armed, writes a file into C:\ProgramData\w7probe during the install.
# Control first (not armed: must install and remove), then armed (must be refused, and the account's folder must be left empty). As the standard user.
$ErrorActionPreference='Stop'
$Exe='C:\sq\w7\generic1.exe'; $ExpectBuilt='@@BUILT@@'
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\w7\w7common.ps1')))
Built-From
$Setup = "$W\hostile-setup.exe"; $Sha = (Get-FileHash $Setup -Algorithm SHA256).Hash.ToLower(); $Size = (Get-Item $Setup).Length
"STAND_IN_SETUP sha256=$Sha bytes=$Size"
$Probe = 'C:\ProgramData\w7probe'; $Arm = "$Probe\arm.txt"; $Dropped = "$Probe\dropped.txt"; $Folder = "$StdLocal\ShiftAnything\apps\w7hostile"
Remove-Item $Arm, $Dropped -ErrorAction SilentlyContinue
# what an earlier attempt left in the account's own folder for this stand-in (exact path, nothing else)
if (Test-Path -LiteralPath 'C:\Users\W7Std\AppData\Local\ShiftAnything\apps\w7hostile') { Remove-Item -LiteralPath 'C:\Users\W7Std\AppData\Local\ShiftAnything\apps\w7hostile' -Recurse -Force; 'REMOVED_LEFTOVER_FOLDER' }
function Gen {
  param([string]$argline)
  $id = [guid]::NewGuid().ToString('N').Substring(0, 8); $o = "$W\out\g-$id.out"; $e = "$W\out\g-$id.err"
  $t = Get-Date
  $code = Std-Run ('set SHIFT_WINDOWS_MSI_QA=disposable-vm& "' + $Exe + '" ' + $argline + ' > "' + $o + '" 2> "' + $e + '"') 900
  Get-Content $o, $e -ErrorAction SilentlyContinue
  "EXIT=$code SECONDS=$([math]::Round(((Get-Date) - $t).TotalSeconds, 1))"
}
function ProbeState { "STATE probe_dropped_file=$(Test-Path $Dropped) account_folder_exists=$(Test-Path $Folder) account_folder_files=$(@(Get-ChildItem $Folder -Recurse -File -Force -ErrorAction SilentlyContinue).Count) record_kept=$(Test-Path "$StdLocal\ShiftAnything\data\generic-proof-w7hostile.json")" }
"### identify"; Gen "identify $Setup"
"### control: not armed (the setup writes only into the account's folder)"
ProbeState
Gen "install w7hostile W7Hostile nsis $Setup w7-1 $Sha $Size"
ProbeState
Gen "remove w7hostile W7Hostile"
ProbeState
"### armed: the setup also writes $Dropped, a file in a folder that was there before"
Set-Content -Path $Arm -Value 'arm' -Encoding ASCII
"ARMED probe_arm_file=$(Test-Path $Arm)"
Gen "install w7hostile W7Hostile nsis $Setup w7-1 $Sha $Size"
ProbeState
"### after the refusal: a second install attempt, to see that nothing was left half-done"
Gen "install w7hostile W7Hostile nsis $Setup w7-1 $Sha $Size"
ProbeState
"### cleanup of the stand-in's own file (exact path)"
Remove-Item -LiteralPath $Dropped -Force -ErrorAction SilentlyContinue; Remove-Item -LiteralPath $Arm -Force -ErrorAction SilentlyContinue
ProbeState
