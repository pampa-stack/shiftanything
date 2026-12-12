# ZIP path of #526 in the disposable VM A: LocalSend 1.19.0 portable ZIP, the file whose
# SHA-256 and size match the reviewed receipt (ct026-localsend-v1.19.0.json), through the
# official per-user install and remove. Runs as W7Std (Std-Run). No dialog is clicked.
$ErrorActionPreference='Stop'
# Guard: this script only runs in the disposable VM A (marker file + machine name), before anything is touched.
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\\sq\\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\\sq\\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A: this script only runs in the disposable VM A' }
'GUARD_OK vm-a ' + $env:COMPUTERNAME
$Exe='C:\\sq\\w7\\generic@@N@@.exe'; $ExpectBuilt='@@BUILT@@'
$W = 'C:\\sq\\w7'
foreach ($f in @('w7common.ps1', 'generic@@N@@.exe', 'w7-526-localsend.zip')) {
  Invoke-WebRequest ('http://10.0.2.2:8765/f/w7-526-' + $f) -OutFile ($W + '\' + $f) -UseBasicParsing
}
if ((Get-FileHash 'C:\\sq\\w7\\generic@@N@@.exe' -Algorithm SHA256).Hash.ToLower() -ne '@@SHA@@') { throw 'BUILD_MISMATCH generic@@N@@.exe' }
if ((Get-FileHash 'C:\\sq\\w7\\w7-526-localsend.zip' -Algorithm SHA256).Hash.ToLower() -ne '@@PKG_SHA@@') { throw 'PACKAGE_MISMATCH w7-526-localsend.zip' }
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
'### zip install (LocalSend 1.19.0, 26 MB)'
Gen 'install localsend LocalSend zip C:\sq\w7\w7-526-localsend.zip v1.19.0 @@PKG_SHA@@ @@PKG_SIZE@@' 'zip-install' 300
'### zip remove'
Gen 'remove localsend LocalSend' 'zip-remove' 200
'### leftovers'
Gen 'sweep' 'zip-sweep' 120
'### done'
