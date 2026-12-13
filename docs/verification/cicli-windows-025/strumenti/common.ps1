# Shared steps of one AX42 lot cycle in the disposable Windows VM. The job sets $App, $Proc and $Old/$New first.
$env:SHIFT_WINDOWS_MSI_QA = 'disposable-vm'
$env:SHIFT_WINDOWS_MSI_RELEASES = 'C:\sq\ct025\releases'
$env:SHIFT_WINDOWS_MSI_JOB_SECS = '3600'
$exe = 'C:\sq\ct025\src\target\x86_64-pc-windows-msvc\release\examples\verify_windows_msi.exe'
$marker = "C:\sq\ct025\marker-$App.txt"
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
}
"@
}
if (-not ([System.Management.Automation.PSTypeName]'CycleOwnedDialog').Type) {
  Add-Type @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class CycleOwnedDialog {
  delegate bool EnumProc(IntPtr h, IntPtr arg);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc callback, IntPtr arg);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] static extern IntPtr GetWindow(IntPtr h, uint command);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder text, int length);
  [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr h, uint attribute, out int value, int size);
  public static string Title(IntPtr h) {
    var title = new StringBuilder(512);
    GetWindowText(h, title, title.Capacity);
    return title.ToString();
  }
  public static IntPtr Find(uint[] processIds) {
    const uint GW_OWNER = 4, DWMWA_CLOAKED = 14;
    IntPtr result = IntPtr.Zero;
    EnumWindows(delegate(IntPtr h, IntPtr arg) {
      uint pid;
      GetWindowThreadProcessId(h, out pid);
      if (Array.IndexOf(processIds, pid) < 0 || !IsWindowVisible(h) || GetWindow(h, GW_OWNER) == IntPtr.Zero) return true;
      int cloaked;
      if (DwmGetWindowAttribute(h, DWMWA_CLOAKED, out cloaked, sizeof(int)) != 0 || cloaked != 0 || Title(h).Length == 0) return true;
      result = h;
      return false;
    }, IntPtr.Zero);
    return result;
  }
}
"@
}
# Output goes to files, not a pipe: an app the launcher opens must not hold this job's pipe open.
function V {
  param([string[]]$a)
  "### $($a -join ' ')"
  $o = 'C:\sq\ct025\out\v.out'; $e = 'C:\sq\ct025\out\v.err'
  New-Item -ItemType Directory -Force C:\sq\ct025\out | Out-Null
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
function Win {
  "### window"
  $processes = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue)
  $w = @($processes | Where-Object { $_.MainWindowHandle -ne 0 -and [WAX]::IsWindowVisible($_.MainWindowHandle) })
  if ($w.Count) { $h = $w[0].MainWindowHandle } else {
    # First-run dialogs can be visible while their owner has no visible main window.
    $h = [CycleOwnedDialog]::Find([uint32[]]@($processes | ForEach-Object Id))
    if ($h -eq [IntPtr]::Zero) { 'NO_WINDOW'; return }
  }
  [WAX]::ShowWindow($h, 9) | Out-Null; [WAX]::SetForegroundWindow($h) | Out-Null; Start-Sleep 3
  $r = New-Object WAX+RECT
  [WAX]::DwmGetWindowAttribute($h, 9, [ref]$r, 16) | Out-Null
  "WINDOW $($r.L) $($r.T) $($r.R) $($r.B) $([CycleOwnedDialog]::Title($h))"
}
function Close-App {
  "### close"; Procs
  $p = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue); if ($p.Count) { $p | Stop-Process -Force }; "CLOSED $($p.Count)"
  # Windows' firewall prompt ("Do you want to allow public and private networks to access this app?") stays on the screen after its app is closed.

  Start-Sleep 3
}
function Check {
  "### check"
  if ((Get-Content $marker -ErrorAction SilentlyContinue) -eq 'synthetic user data') { "MARKER_PRESERVED $marker" } else { 'MARKER_CHANGED' }
  foreach ($x in $Exes) { "EXE_PRESENT $x = $(Test-Path $x)" }
  "UNINSTALL_ENTRIES_LEFT=$(@(Get-ItemProperty $keys -ErrorAction SilentlyContinue | Where-Object { $Names -contains $_.DisplayName -or ($Prefix -and "$($_.DisplayName)".StartsWith($Prefix)) }).Count)"
  "MARKER_LEFT_FOR_INSPECTION $marker"
}
