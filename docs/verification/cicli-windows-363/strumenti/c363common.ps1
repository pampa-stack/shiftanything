# Shared steps of one #363 cycle in the disposable VM A. The job sets $App, $Proc, $Exes, $Names, $Prefix and $Exe first.
$ProgressPreference = 'SilentlyContinue'
$env:SHIFT_WINDOWS_MSI_QA = 'disposable-vm'
$env:SHIFT_WINDOWS_MSI_RELEASES = 'C:\sq\ct363\releases'
$env:SHIFT_WINDOWS_MSI_JOB_SECS = '3600'
$W = 'C:\sq\ct363'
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
if (-not ([System.Management.Automation.PSTypeName]'WAX4').Type) {
  Add-Type @"
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class WAX4 {
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc p, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  // Top-level windows of the given processes that have a title, shown or not (a tray app keeps its window hidden).
  public static List<IntPtr> Titled(uint[] pids) {
    var r = new List<IntPtr>();
    EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p); if (Array.IndexOf(pids, p) >= 0) { var s = new StringBuilder(256); GetWindowText(h, s, 256); var t = s.ToString(); if (t.Length > 0 && t != "Default IME" && !t.StartsWith("MSCTFIME")) r.Add(h); } return true; }, IntPtr.Zero);
    return r;
  }
}
"@
}
function V {
  param([string[]]$a)
  "### $($a -join ' ')"
  $o = "$W\out\v.out"; $e = "$W\out\v.err"
  New-Item -ItemType Directory -Force "$W\out" | Out-Null
  $p = Start-Process -FilePath $Exe -ArgumentList (@($App) + $a) -RedirectStandardOutput $o -RedirectStandardError $e -NoNewWindow -PassThru
  $null = $p.Handle; $p.WaitForExit()
  Get-Content $o, $e
  "EXIT=$($p.ExitCode)"
  if ($p.ExitCode -ne 0) { throw ("STEP_FAILED $($a -join ' ') EXIT=$($p.ExitCode)`n" + ((Get-Content $o, $e) -join "`n")) }
}
function Procs { Get-Process -Name $Proc -ErrorAction SilentlyContinue | Select-Object Name, Id, MainWindowTitle, @{n='FileVersion';e={$_.MainModule.FileVersionInfo.FileVersion}}, @{n='ProductVersion';e={$_.MainModule.FileVersionInfo.ProductVersion}}, @{n='Path';e={$_.Path}} | Format-Table -AutoSize | Out-String -Width 250 }
# The app's main window, brought to the front; returns its rectangle so Shot can capture only that.
function Win {
  "### window"
  $w = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 -and [WAX]::IsWindowVisible($_.MainWindowHandle) })
  $h = $null
  if ($w.Count) { $h = $w[0].MainWindowHandle } else {
    # An app that lives in the tray keeps its main window hidden: show that window (the app's own, with its own content) for the capture.
    $ids = [uint32[]]@(Get-Process -Name $Proc -ErrorAction SilentlyContinue | ForEach-Object Id)
    $hs = @(if ($ids.Count) { [WAX4]::Titled($ids) })
    if (-not $hs.Count) { 'NO_WINDOW'; $script:Rect = $null; return }
    "HIDDEN_WINDOW_SHOWN handle=$($hs[0])"; $h = $hs[0]; [WAX]::ShowWindow($h, 9) | Out-Null; Start-Sleep 5
  }
  # The launcher's own window can cover the app: put the app on top for the capture only (topmost, then back to normal), leaving the launcher as it is.
  [WAX]::ShowWindow($h, 9) | Out-Null; [WAX2]::SetWindowPos($h, [IntPtr](-1), 0, 0, 0, 0, 0x43) | Out-Null; [WAX]::SetForegroundWindow($h) | Out-Null; $script:Top = $h; Start-Sleep 3
  $r = New-Object WAX+RECT
  [WAX]::DwmGetWindowAttribute($h, 9, [ref]$r, 16) | Out-Null
  # A window that opens partly off the screen is moved so its title bar shows (position only; the size stays).
  if ($r.L -lt 0 -or $r.T -lt 0) { [WAX2]::SetWindowPos($h, [IntPtr]::Zero, [Math]::Max($r.L, 5), [Math]::Max($r.T, 5), 0, 0, 0x0005) | Out-Null; Start-Sleep 2; [WAX]::DwmGetWindowAttribute($h, 9, [ref]$r, 16) | Out-Null }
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
      Where-Object { $_.FullName -match $Like -and $_.FullName -notlike '*\ShiftAnything\*' -and $_.FullName -notmatch '\\(Cache|Code Cache|GPUCache|Crashpad|Temp)\\' -and $_.LastWriteTime -ge $Since } |
      ForEach-Object { '{0} {1} {2}' -f $_.FullName, $_.Length, (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower() }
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

# ---- #363: proof files, i.e. files the app itself wrote (or its bundled tool), measured before and after the update ----
# Where the installed copy lives, read from what the backend detects.
function AppDir {
  $o = & $Exe $App detect 2>&1 | Out-String
  $m = [regex]::Match($o, 'BEFORE .*?location=(.+?) package=')
  if (-not $m.Success) { throw "STEP_FAILED no location in detect: $o" }
  $loc = $m.Groups[1].Value.Trim() -replace '^\\\\\?\\', ''
  if (Test-Path -LiteralPath $loc -PathType Leaf) { Split-Path $loc } else { $loc }
}
# name, size, SHA-256 of every file under the given paths (files or folders), sorted: the proof set.
function Proof {
  param([string[]]$Paths)
  $Paths | ForEach-Object {
    if (Test-Path -LiteralPath $_ -PathType Container) { Get-ChildItem -LiteralPath $_ -Recurse -File -Force } elseif (Test-Path -LiteralPath $_) { Get-Item -LiteralPath $_ -Force }
  } | Sort-Object FullName | ForEach-Object { '{0} {1} {2}' -f $_.FullName, $_.Length, (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLower() }
}
function SaveProof { param([int]$n); $f = @(Proof $ProofPaths); Lines "$D\proof-$n.txt" @($f); "PROOF_FILES_$n=$($f.Count)"; $f }
function CompareProof {
  param([int]$a, [int]$b, [string]$label)
  $x = @(Get-Content "$D\proof-$a.txt"); $y = @(Get-Content "$D\proof-$b.txt")
  $diff = @(); foreach ($l in $x) { if ($y -notcontains $l) { $diff += [pscustomobject]@{ SideIndicator = '<='; InputObject = $l } } }; foreach ($l in $y) { if ($x -notcontains $l) { $diff += [pscustomobject]@{ SideIndicator = '=>'; InputObject = $l } } }
  "$label=$(($diff.Count -eq 0) -and ($x.Count -gt 0)) (files $($x.Count) vs $($y.Count))"
  $diff | ForEach-Object { "  DIFF $($_.SideIndicator) $($_.InputObject)" }
}
# Runs a program of the installed app (its own tool), shows its output, fails the step on a non-zero exit. Arguments with spaces must carry their own quotes.
function Run {
  param([string]$File, [string[]]$a, [int]$Secs = 180)
  $o = "$W\out\r.out"; $e = "$W\out\r.err"; New-Item -ItemType Directory -Force "$W\out" | Out-Null
  "### $(Split-Path $File -Leaf) $($a -join ' ')"
  $p = Start-Process -FilePath $File -ArgumentList $a -RedirectStandardOutput $o -RedirectStandardError $e -NoNewWindow -PassThru
  $null = $p.Handle
  if (-not $p.WaitForExit($Secs * 1000)) { $p.Kill(); throw "STEP_FAILED timeout $File" }
  $global:RunOut = ((Get-Content $o -ErrorAction SilentlyContinue) -join "`n"); Get-Content $o, $e -ErrorAction SilentlyContinue
  "EXIT=$($p.ExitCode)"
  if ($p.ExitCode -ne 0) { throw "STEP_FAILED $File $($a -join ' ') EXIT=$($p.ExitCode)" }
}
# Files and folders of the app's own profile folders (the top-level folders of AppData\Roaming and Local whose name contains $Like), to tell later what the cycle added.
function ProfileDirs { foreach ($r in $env:APPDATA, $env:LOCALAPPDATA) { Get-ChildItem -LiteralPath $r -Directory -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -match $Like -and $_.Name -ne 'ShiftAnything' } | ForEach-Object { $_.FullName; Get-ChildItem -LiteralPath $_.FullName -Recurse -Directory -Force -ErrorAction SilentlyContinue | ForEach-Object FullName } } }
function ProfileList { foreach ($r in $env:APPDATA, $env:LOCALAPPDATA) { Get-ChildItem -LiteralPath $r -Directory -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -match $Like -and $_.Name -ne 'ShiftAnything' } | ForEach-Object { Get-ChildItem -LiteralPath $_.FullName -Recurse -File -Force -ErrorAction SilentlyContinue | ForEach-Object FullName } } }
function Lines { param([string]$Path, [string[]]$Items); [IO.File]::WriteAllLines($Path, [string[]]@($Items)) }
function SameLines { param([string]$a, [string]$b); ((@(Get-Content $a)) -join "`n") -eq ((@(Get-Content $b)) -join "`n") }
# What the app's own folder holds after the removal (the empty folders left by #354 show here).
function AppFolder { $p = "$env:LOCALAPPDATA\ShiftAnything\apps\$App"; "APP_DIR_PRESENT=$(Test-Path -LiteralPath $p)"; if (Test-Path -LiteralPath $p) { Get-ChildItem -LiteralPath $p -Recurse -Force | ForEach-Object { "  LEFT $($_.FullName) dir=$($_.PSIsContainer)" } } }
