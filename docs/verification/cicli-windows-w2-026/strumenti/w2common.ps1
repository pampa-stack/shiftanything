# Shared steps of one W2 cycle in the disposable VM A. The job sets $App, $Proc, $Exes, $Names, $Prefix and $Exe first.
$ProgressPreference = 'SilentlyContinue'
if ($null -eq $Extra) { $Extra = @() }
$env:SHIFT_WINDOWS_MSI_QA = 'disposable-vm'
$env:SHIFT_WINDOWS_MSI_RELEASES = 'C:\sq\w2\releases'
$env:SHIFT_WINDOWS_MSI_JOB_SECS = '3600'
$W = 'C:\sq\w2'
$keys = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
if (-not ([System.Management.Automation.PSTypeName]'WAX').Type) {
  Add-Type -AssemblyName System.Drawing; Add-Type -AssemblyName System.Windows.Forms
  Add-Type @"
using System; using System.Runtime.InteropServices;
public static class WAX {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out RECT r, int s);
}
"@
}
if (-not ([System.Management.Automation.PSTypeName]'WAX2').Type) {
  Add-Type @"
using System; using System.Runtime.InteropServices;
public static class WAX2 {
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint flags);
}
"@
}
if (-not ([System.Management.Automation.PSTypeName]'WAX3').Type) {
  Add-Type @"
using System; using System.Runtime.InteropServices;
public static class WAX3 {
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
}
"@
}
# The verifier runs with a reduced token (see reduced.ps1): the same account, NOT elevated, as a standard user's launcher would be. The launcher
# refuses to run a setup when it is elevated, so the cycles must not run it elevated.
. ([scriptblock]::Create([IO.File]::ReadAllText("$W\w2reduced.ps1")))
function Reduced-Check {
  "### reduced token"
  $f = "$W\out\reduced-check.txt"; New-Item -ItemType Directory -Force "$W\out" | Out-Null; Remove-Item $f -ErrorAction SilentlyContinue
  $line = 'cmd /s /c "reg add HKLM\Software\W2ReducedTest /f > "' + $f + '" 2>&1"'
  $code = [Reduced2]::Run($line, 60000, $true, $true, 0)
  "REDUCED_HKLM_WRITE exit=$code $((Get-Content $f -ErrorAction SilentlyContinue) -join ' ')"
  if (Test-Path 'HKLM:\Software\W2ReducedTest') { Remove-Item 'HKLM:\Software\W2ReducedTest' -Force; 'REDUCED_TOKEN_WROTE_HKLM (removed)' }
}
function V {
  param([string[]]$a)
  "### $($a -join ' ')"
  $o = "$W\out\v.out"; $e = "$W\out\v.err"
  New-Item -ItemType Directory -Force "$W\out" | Out-Null
  Remove-Item $o, $e -ErrorAction SilentlyContinue
  $line = 'cmd /s /c "set SHIFT_WINDOWS_MSI_QA=disposable-vm& set SHIFT_WINDOWS_MSI_RELEASES=' + $env:SHIFT_WINDOWS_MSI_RELEASES + '& set SHIFT_WINDOWS_MSI_JOB_SECS=3600& "' + $Exe + '" ' + $App + ' ' + ($a -join ' ') + ' > "' + $o + '" 2> "' + $e + '""'
  $code = [Reduced2]::Run($line, 7200000, $true, $true, 0)
  Get-Content $o, $e -ErrorAction SilentlyContinue
  "EXIT=$code"
  if ($code -ne 0) { throw ("STEP_FAILED $($a -join ' ') EXIT=$code`n" + ((Get-Content $o, $e -ErrorAction SilentlyContinue) -join "`n")) }
}
function Procs { Get-Process -Name $Proc -ErrorAction SilentlyContinue | Select-Object Name, Id, MainWindowTitle, @{n='FileVersion';e={$_.MainModule.FileVersionInfo.FileVersion}}, @{n='Path';e={$_.Path}} | Format-Table -AutoSize | Out-String -Width 250 }
# The app's main window, brought to the front; returns its rectangle so Shot can capture only that.
function Win {
  "### window"
  # A Windows Security prompt (the firewall asking about an app's server) belongs to the system, not to the app: it is closed without answering, so it does not cover the capture.
  $prompts = @(Get-Process -Name PickerHost -ErrorAction SilentlyContinue); if ($prompts.Count) { $prompts | Stop-Process -Force; "SYSTEM_PROMPT_CLOSED=$($prompts.Count)"; Start-Sleep 2 }
  $w = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 -and [WAX]::IsWindowVisible($_.MainWindowHandle) })
  if (-not $w.Count) { 'NO_WINDOW'; $script:Rect = $null; return }
  $h = $w[0].MainWindowHandle
  # The launcher's own window can cover the app: put the app on top for the capture only (topmost, then back to normal), leaving the launcher as it is.
  [WAX]::ShowWindow($h, 9) | Out-Null; [WAX2]::SetWindowPos($h, [IntPtr](-1), 0, 0, 0, 0, 0x43) | Out-Null; [WAX]::SetForegroundWindow($h) | Out-Null; $script:Top = $h; Start-Sleep 3
  $r = New-Object WAX+RECT
  [WAX]::DwmGetWindowAttribute($h, 9, [ref]$r, 16) | Out-Null
  $script:Rect = $r
  "WINDOW $($r.L) $($r.T) $($r.R) $($r.B) $($w[0].MainWindowTitle)"
}
# Capture of the app's window only, from inside the guest, uploaded to the relay's /up.
function Shot {
  param([string]$name)
  if (-not $script:Rect) { "NO_CAPTURE $name"; return }
  $r = $script:Rect; $l = [Math]::Max(0, $r.L); $t = [Math]::Max(0, $r.T)
  $sw = [System.Windows.Forms.SystemInformation]::VirtualScreen
  $wd = [Math]::Min($r.R, $sw.Width) - $l; $ht = [Math]::Min($r.B, $sw.Height - 48) - $t
  if ($wd -lt 50 -or $ht -lt 50) { "WINDOW_TOO_SMALL $name"; return }
  $bmp = New-Object System.Drawing.Bitmap $wd, $ht
  $g = [System.Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($l, $t, 0, 0, $bmp.Size); $g.Dispose()
  if ($script:Top) { [WAX2]::SetWindowPos($script:Top, [IntPtr](-2), 0, 0, 0, 0, 0x43) | Out-Null }
  $f = "$W\out\$name"; $bmp.Save($f, [System.Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
  Invoke-RestMethod -Method Put -Uri "http://10.0.2.2:8765/up/$name" -InFile $f -UseBasicParsing | Out-Null
  "SHOT $name $wd x $ht sha256=$((Get-FileHash $f -Algorithm SHA256).Hash.ToLower())"
  Remove-Item $f -Force
}
function Close-App {
  "### close"; Procs
  # An ordinary close first (some apps write their data when they quit); a forced stop only for what is still there after 10 s.
  $p = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue)
  $p | Where-Object { $_.MainWindowHandle -ne 0 } | ForEach-Object { $null = $_.CloseMainWindow() }
  for ($i = 0; $i -lt 10 -and @(Get-Process -Name $Proc -ErrorAction SilentlyContinue).Count; $i++) { Start-Sleep 1 }
  $left = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue); if ($left.Count) { $left | Stop-Process -Force }
  # Helper processes the app starts (a server, watchers) are stopped too, or they keep its files open.
  foreach ($n in $Extra) { Get-Process -Name $n -ErrorAction SilentlyContinue | Stop-Process -Force }
  "CLOSED $($p.Count) forced=$($left.Count)"
  Start-Sleep 3
}
# Files the app itself created under the user's profile since $Since (name, size, SHA-256), apart from the launcher's own folder and Windows' own.
function AppFiles {
  param([datetime]$Since, [string]$Like, [string[]]$Also = @())
  # Portable apps keep their data beside the program: the wildcard paths in $Also name those files.
  foreach ($a in $Also) { Get-ChildItem -Path $a -File -Force -ErrorAction SilentlyContinue | ForEach-Object { '{0} {1} {2}' -f $_.FullName, $_.Length, (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower() } }
  foreach ($root in $env:APPDATA, $env:LOCALAPPDATA) {
    Get-ChildItem -LiteralPath $root -Recurse -File -Force -ErrorAction SilentlyContinue |
      Where-Object { $_.FullName -like "*$Like*" -and $_.FullName -notlike '*\ShiftAnything\*' -and $_.FullName -notmatch '\\(Cache|Code Cache|GPUCache|Crashpad|Temp)\\' -and $_.LastWriteTime -ge $Since } |
      ForEach-Object { $h = (Get-FileHash $_.FullName -Algorithm SHA256 -ErrorAction SilentlyContinue).Hash; '{0} {1} {2}' -f $_.FullName, $_.Length, $(if ($h) { $h.ToLower() } else { 'IN_USE' }) }
  }
}
function Check {
  "### check"
  foreach ($x in $Exes) { "EXE_PRESENT $x = $(Test-Path $x)" }
  "UNINSTALL_ENTRIES_LEFT=$(@(Get-ItemProperty $keys -ErrorAction SilentlyContinue | Where-Object { $Names -contains $_.DisplayName -or ($Prefix -and "$($_.DisplayName)".StartsWith($Prefix)) }).Count)"
}

# Clicks inside the window found by the last Win: dx from its left edge, dy from its bottom edge (the OK of a dialog).
function ClickIn {
  param([int]$dx, [int]$dy)
  if (-not $script:Rect) { 'NO_CLICK'; return }
  $x = $script:Rect.L + $dx; $y = $script:Rect.B - $dy
  [WAX3]::SetCursorPos($x, $y) | Out-Null; Start-Sleep -Milliseconds 300
  [WAX3]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 100; [WAX3]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
  "CLICK $x $y"; Start-Sleep 3
}

# ---- Scope of a setup program: what it wrote outside the user's own account (lot W2) ----
# Snap writes one line per thing a setup may leave behind in the machine's areas; Scope compares two snapshots.
function Snap {
  param([string]$name)
  $lines = @()
  foreach ($k in 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall', 'HKLM:\Software', 'HKLM:\Software\WOW6432Node') {
    Get-ChildItem $k -ErrorAction SilentlyContinue | ForEach-Object { $lines += "HKLM $k\$($_.PSChildName)" }
  }
  Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' -ErrorAction SilentlyContinue | ForEach-Object { $lines += "HKCU-UNINSTALL $($_.PSChildName)" }
  foreach ($d in $env:ProgramFiles, ${env:ProgramFiles(x86)}, $env:ProgramData) { Get-ChildItem $d -Directory -Force -ErrorAction SilentlyContinue | ForEach-Object { $lines += "MACHINE-FOLDER $($_.FullName)" } }
  Get-ChildItem $env:ProgramData\Microsoft\Windows\'Start Menu'\Programs -Force -ErrorAction SilentlyContinue | ForEach-Object { $lines += "ALLUSERS-STARTMENU $($_.FullName)" }
  Get-Service -ErrorAction SilentlyContinue | ForEach-Object { $lines += "SERVICE $($_.Name)" }
  $lines | Sort-Object | Set-Content "$W\snap-$name.txt"
  "SNAP $name $($lines.Count)"
}
function Scope {
  param([string]$a, [string]$b)
  $x = Get-Content "$W\snap-$a.txt"; $y = Get-Content "$W\snap-$b.txt"
  $new = @(Compare-Object $x $y | Where-Object { $_.SideIndicator -eq '=>' } | ForEach-Object { $_.InputObject })
  $gone = @(Compare-Object $x $y | Where-Object { $_.SideIndicator -eq '<=' } | ForEach-Object { $_.InputObject })
  $new | ForEach-Object { "SCOPE_NEW $_" }; $gone | ForEach-Object { "SCOPE_GONE $_" }
  $machine = @($new | Where-Object { $_ -match '^(HKLM|MACHINE-FOLDER|ALLUSERS-STARTMENU|SERVICE) ' })
  "SCOPE_MACHINE_NEW=$($machine.Count) SCOPE_USER_NEW=$(@($new | Where-Object { $_ -match '^HKCU-UNINSTALL ' }).Count)"
}
