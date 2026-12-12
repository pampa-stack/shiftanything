# Proof of #512 in the disposable VM A: after the launcher ends the job of a hung
# installer, every look of the 5-second grace counts (PID list, not only the count).
# Case A (w7hung.cmd: 25 ping children, then hangs): the grace must still see the
# children being reaped and refuse with their names, never "Nothing was kept".
# Case B (w7hang.cmd: hangs alone): the job is empty after the end.
# Runs elevated like every VM-A job; the driver itself runs as W7Std (Std-Run).
# The driver waits like the launcher with a caller-given limit (@@LONGEST@@ s here)
# instead of the half hour; everything else (job object, PID list, grace) is the
# shipped code. No dialog is clicked; all output is text.
$ErrorActionPreference='Stop'
# Guard: this script only runs in the disposable VM A (marker file + machine name), before anything is touched.
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\\sq\\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\\sq\\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A: this script only runs in the disposable VM A' }
'GUARD_OK vm-a ' + $env:COMPUTERNAME
$Exe='C:\\sq\\w7\\hung@@N@@.exe'; $ExpectBuilt='@@BUILT@@'
$W = 'C:\\sq\\w7'
foreach ($f in @('w7common.ps1', 'hung@@N@@.exe', 'w7hung.cmd', 'w7hang.cmd')) {
  Invoke-WebRequest ('http://10.0.2.2:8765/f/w7-512-' + $f) -OutFile ($W + '\' + $f) -UseBasicParsing
}
if ((Get-FileHash 'C:\\sq\\w7\\hung@@N@@.exe' -Algorithm SHA256).Hash.ToLower() -ne '@@SHA@@') { throw 'BUILD_MISMATCH hung@@N@@.exe' }
Set-Content -Path ($Exe + '.built-from') -Value $ExpectBuilt -Encoding ASCII
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\\sq\\w7\\w7common.ps1')))
Built-From
Std-Check
function Gen {
  param([string]$argline, [string]$label)
  $o = "$W\\out\\g-512-$label.out"; $e = "$W\\out\\g-512-$label.err"
  $t = Get-Date
  $code = Std-Run ('"' + $Exe + '" ' + $argline + ' > "' + $o + '" 2> "' + $e + '"') 400
  $text = @(Get-Content $o, $e -ErrorAction SilentlyContinue)
  $text | ForEach-Object { "  | $_" }
  "  EXIT=$code SECONDS=$([math]::Round(((Get-Date) - $t).TotalSeconds, 1))"
}
function Leftovers {
  param([string]$label)
  $pings = @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object { $_.Name -eq 'ping.exe' })
  $mine = @($pings | Where-Object { try { (Invoke-CimMethod -InputObject $_ -MethodName GetOwner).User -eq 'W7Std' } catch { $false } })
  "LEFTOVER $label ping_total=$($pings.Count) ping_w7std=$($mine.Count)"
}
'### case A: hung setup with heavy children (90 s limit + 5 s grace)'
Gen '90 C:\Windows\System32\cmd.exe /c C:\sq\w7\w7hung.cmd' 'a'
'CHILDREN_ALIVE_BEFORE_END powershell_count=' + ((Get-Content "$W\out\hung-ps.txt" -Raw -ErrorAction SilentlyContinue).Trim()) + ' ping_count=' + ((Get-Content "$W\out\hung-children.txt" -Raw -ErrorAction SilentlyContinue).Trim())
Leftovers 'after-A'
Start-Sleep 10
'### case B: hung setup alone (60 s limit + 5 s grace)'
Gen '60 C:\Windows\System32\cmd.exe /c C:\sq\w7\w7hang.cmd' 'b'
Leftovers 'after-B'
'### done'
