# MSI path of #526 in the disposable VM A: DeskFlow 1.27.0 x64 MSI, the file whose
# SHA-256 and size match the reviewed receipt (ct026-deskflow-v1.27.0.json), through the
# official per-user install (msiexec, no elevation) and remove. Runs as W7Std (Std-Run).
# No dialog is clicked; a consent prompt would fail the run, not be answered.
$ErrorActionPreference='Stop'
# Guard: this script only runs in the disposable VM A (marker file + machine name), before anything is touched.
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\\sq\\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\\sq\\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A: this script only runs in the disposable VM A' }
'GUARD_OK vm-a ' + $env:COMPUTERNAME
$Exe='C:\\sq\\w7\\generic@@N@@.exe'; $ExpectBuilt='@@BUILT@@'
$W = 'C:\\sq\\w7'
foreach ($f in @('w7common.ps1', 'generic@@N@@.exe', 'w7-526-deskflow.msi')) {
  Invoke-WebRequest ('http://10.0.2.2:8765/f/w7-526-' + $f) -OutFile ($W + '\' + $f) -UseBasicParsing
}
if ((Get-FileHash 'C:\\sq\\w7\\generic@@N@@.exe' -Algorithm SHA256).Hash.ToLower() -ne '@@SHA@@') { throw 'BUILD_MISMATCH generic@@N@@.exe' }
if ((Get-FileHash 'C:\\sq\\w7\\w7-526-deskflow.msi' -Algorithm SHA256).Hash.ToLower() -ne '@@PKG_SHA@@') { throw 'PACKAGE_MISMATCH w7-526-deskflow.msi' }
Set-Content -Path ($Exe + '.built-from') -Value $ExpectBuilt -Encoding ASCII
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\\sq\\w7\\w7common.ps1')))
Built-From
Std-Check
function Gen {
  param([string]$argline, [string]$label, [int]$timeout)
  $o = "$W\\out\\g-526-$label.out"; $e = "$W\\out\\g-526-$label.err"
  $t = Get-Date
  $code = Std-Run ('set SHIFT_WINDOWS_MSI_QA=disposable-vm& "' + $Exe + '" ' + $argline + ' > "' + $o + '" 2> "' + $e + '"') $timeout
  $text = @(Get-Content $o, $e -ErrorAction SilentlyContinue)
  $text | ForEach-Object { "  | $_" }
  "  EXIT=$code SECONDS=$([math]::Round(((Get-Date) - $t).TotalSeconds, 1))"
}
'### msi install (DeskFlow 1.27.0 x64, per user)'
Gen 'install deskflow DeskFlow msi C:\sq\w7\w7-526-deskflow.msi v1.27.0 @@PKG_SHA@@ @@PKG_SIZE@@' 'msi-install' 350
'### msi remove'
Gen 'remove deskflow DeskFlow' 'msi-remove' 150
'### leftovers'
Gen 'sweep' 'msi-sweep' 120
'### done'
