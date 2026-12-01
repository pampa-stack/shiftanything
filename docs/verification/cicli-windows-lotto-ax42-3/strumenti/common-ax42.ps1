# Shared steps of one AX42 lot cycle in the disposable Windows VM. The job sets $App, $Proc and $Old/$New first.
$env:SHIFT_WINDOWS_MSI_QA = 'disposable-vm'
$env:SHIFT_WINDOWS_MSI_RELEASES = 'C:\sq\wax\releases'
$env:SHIFT_WINDOWS_MSI_JOB_SECS = '3600'
$exe = 'C:\sq\target\x86_64-pc-windows-msvc\release\examples\verify_windows_msi.exe'
$marker = "$env:APPDATA\ShiftQaAx42\$App.txt"
$keys = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
if (-not ([System.Management.Automation.PSTypeName]'WAX').Type) {
  Add-Type @"
using System; using System.Runtime.InteropServices;
public static class WAX {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out RECT r, int s);
  public delegate bool EnumWindowsProc(IntPtr h, IntPtr x);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc p, IntPtr x);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern int GetWindowText(IntPtr h, System.Text.StringBuilder s, int n);
}
"@
}
# Output goes to files, not a pipe: an app the launcher opens must not hold this job's pipe open.
function V {
  param([string[]]$a)
  "### $($a -join ' ')"
  $o = 'C:\sq\wax\out\v.out'; $e = 'C:\sq\wax\out\v.err'
  New-Item -ItemType Directory -Force C:\sq\wax\out | Out-Null
  $p = Start-Process -FilePath $exe -ArgumentList (@($App) + $a) -RedirectStandardOutput $o -RedirectStandardError $e -NoNewWindow -PassThru
  $null = $p.Handle; $p.WaitForExit()
  Get-Content $o, $e
  "EXIT=$($p.ExitCode)"
  # A failed step ends the cycle: the job stops here and the host script stops after it. The runner
  # keeps only the error of a job that throws, so the error carries this step's output.
  if ($p.ExitCode -ne 0) { throw ("STEP_FAILED $($a -join ' ') EXIT=$($p.ExitCode)`n" + ((Get-Content $o, $e) -join "`n")) }
}
function Procs { Get-Process -Name $Proc -ErrorAction SilentlyContinue | Select-Object Name, Id, MainWindowTitle, @{n='FileVersion';e={$_.MainModule.FileVersionInfo.FileVersion}}, @{n='Path';e={$_.Path}} | Format-Table -AutoSize | Out-String -Width 250 }
# The app's main window, brought to the front; its bounds are what the host crops the capture to.
# Tray apps have no visible main window: after their hotkey or preview gesture (see the app's
# after_launch), any other visible top-level window of the process counts, topmost first.
function Win {
  "### window"
  $w = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 -and [WAX]::IsWindowVisible($_.MainWindowHandle) })
  if ($w.Count) {
    $h = $w[0].MainWindowHandle; $title = $w[0].MainWindowTitle
  } else {
    $pids = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue | ForEach-Object { $_.Id })
    $script:found = @()
    $cb = [WAX+EnumWindowsProc]{ param($hh,$xx) if ([WAX]::IsWindowVisible($hh)) { $script:found += @($hh) }; return $true }
    [WAX]::EnumWindows($cb, [System.IntPtr]::Zero) | Out-Null
    $h = $null; $title = $null
    foreach ($hh in $script:found) { $qp = 0; [WAX]::GetWindowThreadProcessId($hh, [ref]$qp) | Out-Null; if ($pids -contains $qp) { $h = $hh; break } }
    if (-not $h) { 'NO_WINDOW'; return }
    $t = New-Object System.Text.StringBuilder 256; [WAX]::GetWindowText($h, $t, 256) | Out-Null; $title = $t.ToString()
  }
  [WAX]::ShowWindow($h, 9) | Out-Null; [WAX]::SetForegroundWindow($h) | Out-Null; Start-Sleep 3
  $r = New-Object WAX+RECT
  [WAX]::DwmGetWindowAttribute($h, 9, [ref]$r, 16) | Out-Null
  "WINDOW $($r.L) $($r.T) $($r.R) $($r.B) $title"
}
function Close-App {
  "### close"; Procs
  $p = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue); if ($p.Count) { $p | Stop-Process -Force }; "CLOSED $($p.Count)"
  # Helpers the app started from its own folder (a server, a tunnel client) keep the folder busy after the app is gone: stop them too.
  $dirs = @($Exes | ForEach-Object { Split-Path $_ })
  $h = @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $p = $null; try { $p = $_.Path } catch {}; $p -and ($dirs | Where-Object { $p.StartsWith($_ + '\', [StringComparison]::OrdinalIgnoreCase) }) })
  if ($h.Count) { $h | Stop-Process -Force }; "CLOSED_HELPERS $($h.Count)"
  # Windows' firewall prompt ("Do you want to allow public and private networks to access this app?") stays on the screen after its app is closed.
  $f = @(Get-Process -Name PickerHost -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowTitle -eq 'Windows Security' }); if ($f.Count) { $f | Stop-Process -Force }; "CLOSED_FIREWALL_PROMPT $($f.Count)"
  Start-Sleep 3
}
function Check {
  "### check"
  if ((Get-Content $marker -ErrorAction SilentlyContinue) -eq 'synthetic user data') { "MARKER_PRESERVED $marker" } else { 'MARKER_CHANGED' }
  foreach ($x in $Exes) { "EXE_PRESENT $x = $(Test-Path $x)" }
  foreach ($x in $Exes) { "FOLDER_LEFT $(Split-Path $x) = $(Test-Path (Split-Path $x))" }
  foreach ($x in $Exes) { $d = Split-Path $x; if (Test-Path $d) { Get-ChildItem $d -Recurse -Force -File -ErrorAction SilentlyContinue | ForEach-Object { "LEFT_FILE $($_.FullName) $($_.Length) bytes" } } }
  $dirs = @($Exes | ForEach-Object { Split-Path $_ })
  "PROCESSES_LEFT=$(@(Get-Process -ErrorAction SilentlyContinue | Where-Object { $p = $null; try { $p = $_.Path } catch {}; $p -and ($dirs | Where-Object { $p.StartsWith($_ + '\', [StringComparison]::OrdinalIgnoreCase) }) }).Count)"
  "UNINSTALL_ENTRIES_LEFT=$(@(Get-ItemProperty $keys -ErrorAction SilentlyContinue | Where-Object { $Names -contains $_.DisplayName -or ($Prefix -and "$($_.DisplayName)".StartsWith($Prefix)) }).Count)"
  Remove-Item -Recurse -Force (Split-Path $marker)
}
