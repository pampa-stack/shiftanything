$result = try { & {
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass -Force
New-Item -ItemType Directory -Force C:\sq\w103\releases | Out-Null
& curl.exe -fsSL -o C:\sq\w103\verify_notepadnext_windows.exe http://10.0.2.2:18728/verifier.exe
[IO.File]::WriteAllText('C:\sq\w103\common-notepad.ps1', @'
# Shared steps of one #103 cycle in the disposable Windows VM. The job sets $App, $Proc and $Old/$New first.
$env:SHIFT_WINDOWS_MSI_QA = 'disposable-vm'
$env:SHIFT_WINDOWS_MSI_RELEASES = 'C:\sq\w103\releases'
$env:SHIFT_WINDOWS_MSI_JOB_SECS = '3600'
$exe = 'C:\sq\w103\verify_notepadnext_windows.exe'
$marker = "$env:APPDATA\ShiftQa103\$App.txt"
$keys = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
if (-not ([System.Management.Automation.PSTypeName]'W103').Type) {
  Add-Type @"
using System; using System.Runtime.InteropServices;
public static class W103 {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out RECT r, int s);
}
"@
}
# Output goes to files, not a pipe: an app the launcher opens must not hold this job's pipe open.
function V {
  param([string[]]$a)
  "### $($a -join ' ')"
  $o = 'C:\sq\w103\out\v.out'; $e = 'C:\sq\w103\out\v.err'
  New-Item -ItemType Directory -Force C:\sq\w103\out | Out-Null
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
  $w = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 -and [W103]::IsWindowVisible($_.MainWindowHandle) })
  if (-not $w.Count) { 'NO_WINDOW'; return }
  $h = $w[0].MainWindowHandle
  [W103]::ShowWindow($h, 9) | Out-Null; [W103]::SetForegroundWindow($h) | Out-Null; Start-Sleep 3
  $r = New-Object W103+RECT
  [W103]::DwmGetWindowAttribute($h, 9, [ref]$r, 16) | Out-Null
  "WINDOW $($r.L) $($r.T) $($r.R) $($r.B) $($w[0].MainWindowTitle)"
}
function Close-App { "### close"; Procs; $p = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue); if ($p.Count) { $p | Stop-Process -Force }; "CLOSED $($p.Count)"; Start-Sleep 3 }
function Check {
  "### check"
  if ((Get-Content $marker -ErrorAction SilentlyContinue) -eq 'synthetic user data') { "MARKER_PRESERVED $marker" } else { 'MARKER_CHANGED' }
  foreach ($x in $Exes) { "EXE_PRESENT $x = $(Test-Path $x)" }
  "UNINSTALL_ENTRIES_LEFT=$(@(Get-ItemProperty $keys -ErrorAction SilentlyContinue | Where-Object { $Names -contains $_.DisplayName -or ($Prefix -and "$($_.DisplayName)".StartsWith($Prefix)) }).Count)"
  if (Test-Path $marker) { 'MARKER_SHA256_AFTER ' + (Get-FileHash $marker -Algorithm SHA256).Hash.ToLower() }
}
'@)
[IO.File]::WriteAllText('C:\sq\w103\releases\notepadnext-v0.14.json', @'
{"tag_name": "v0.14", "prerelease": false, "assets": [{"name": "NotepadNext-v0.14-win64.zip", "size": 14608545, "digest": "sha256:1dfd6013245668489ba60ee37a283a03f32533110c764c6a658ea3f8726b2b04", "browser_download_url": "https://github.com/dail8859/NotepadNext/releases/download/v0.14/NotepadNext-v0.14-win64.zip"}]}
'@)
[IO.File]::WriteAllText('C:\sq\w103\releases\notepadnext-v0.15.json', @'
{"tag_name": "v0.15", "prerelease": false, "assets": [{"name": "NotepadNext-v0.15-win64.zip", "size": 14671502, "digest": "sha256:148aa88d706bb67a7c1f3727953ed686204be52876336971634b0223e6ed2148", "browser_download_url": "https://github.com/dail8859/NotepadNext/releases/download/v0.15/NotepadNext-v0.15-win64.zip"}]}
'@)
$App='notepadnext'; $Proc='NotepadNext'; $Exes=@(); $Names=@('NotepadNext'); $Prefix=$null
. C:\sq\w103\common-notepad.ps1
V detect
V install, 'v0.14'
New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null
'synthetic user data' | Set-Content $marker
'MARKER_SHA256_BEFORE ' + (Get-FileHash $marker -Algorithm SHA256).Hash.ToLower()
V launch
Start-Sleep 25
Procs
Win

} 2>&1 | Out-String -Width 300 } catch { 'STEP_FAILED ' + $_.Exception.Message }
try { Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/notepad_a' -Body ([Text.Encoding]::UTF8.GetBytes($result)) } catch {}
