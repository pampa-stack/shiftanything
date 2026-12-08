# Shared steps of one W2 cycle in the disposable VM A. The job sets $App, $Proc, $Exes, $Names, $Prefix and $Exe first.
$ProgressPreference = 'SilentlyContinue'
if ($null -eq $Extra) { $Extra = @() }
if ($null -eq $ForceClose) { $ForceClose = $false }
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
# The verifier runs as a real standard user (W2Std, made for this lot, outside the Administrators group), never elevated: the launcher refuses to
# run a setup when it is elevated, and a standard user's launcher is what the people who install apps run. The user's password is made at random in
# memory when the account is made and lives only in this session's memory (never in a file, a log or a command line). The process is started with
# the secondary logon (Start-Process -Credential), so its windows appear on this desktop and can be captured.
$StdUser = 'W2Std'; $StdHome = "C:\Users\$StdUser"; $StdRoaming = "$StdHome\AppData\Roaming"; $StdLocal = "$StdHome\AppData\Local"
function Std-Ensure {
  # The password of an account that was removed and made again is not the one this session remembers: remembered only while the account is there.
  if ($global:W2Cred -and (Get-LocalUser -Name $StdUser -ErrorAction SilentlyContinue)) { return }
  $chars = (48..57) + (65..90) + (97..122); $pw = (-join ($chars | Get-Random -Count 20 | ForEach-Object { [char]$_ })) + 'aZ9!'
  $sec = ConvertTo-SecureString $pw -AsPlainText -Force; $pw = $null
  if (Get-LocalUser -Name $StdUser -ErrorAction SilentlyContinue) { Set-LocalUser -Name $StdUser -Password $sec } else { New-LocalUser -Name $StdUser -Password $sec -PasswordNeverExpires -AccountNeverExpires -Description 'Standard user of lot W2 cycles' | Out-Null }
  Add-LocalGroupMember -Group 'Users' -Member $StdUser -ErrorAction SilentlyContinue
  Remove-LocalGroupMember -Group 'Administrators' -Member $StdUser -ErrorAction SilentlyContinue
  icacls $W /grant "${StdUser}:(OI)(CI)M" /T /Q | Out-Null
  $global:W2Cred = New-Object System.Management.Automation.PSCredential("$env:COMPUTERNAME\$StdUser", $sec)
}
# Runs a cmd line as the standard user and waits; returns the exit code of the line. A process made with the secondary logon does not give its
# exit code back to PowerShell (it reads as 0), so the line writes its own ERRORLEVEL to a file that is read here.
function Std-Run {
  param([string]$cmdline, [int]$timeoutSec = 900)
  $null = Std-Ensure
  $codeFile = "$W\out\std-code.txt"; New-Item -ItemType Directory -Force "$W\out" | Out-Null; Remove-Item $codeFile -ErrorAction SilentlyContinue
  $line = "($cmdline) & echo !errorlevel! > `"$codeFile`""
  $p = Start-Process -FilePath "$env:SystemRoot\System32\cmd.exe" -ArgumentList @('/v:on', '/s', '/c', "`"$line`"") -Credential $global:W2Cred -LoadUserProfile -WorkingDirectory $W -WindowStyle Hidden -PassThru
  if (-not $p.WaitForExit($timeoutSec * 1000)) { $p | Stop-Process -Force; return -999 }
  for ($i = 0; $i -lt 20 -and -not (Test-Path $codeFile); $i++) { Start-Sleep -Milliseconds 250 }
  if (-not (Test-Path $codeFile)) { return -998 }
  return [int]((Get-Content $codeFile -Raw).Trim())
}
# The user's own uninstall entries (its registry hive is only loaded while it is logged on, so it is loaded here for a moment).
function Std-Uninstall-Keys {
  # Only reg.exe is used on the user's hive: the PowerShell registry provider left handles on a hive that was then unloaded, and the unhandled
  # exception that came of it ended the PowerShell process that runs the jobs (the relay stood still for hours).
  $hive = "$StdHome\NTUSER.DAT"; if (-not (Test-Path $hive)) { return @() }
  $sid = (Get-LocalUser -Name $StdUser -ErrorAction SilentlyContinue).SID.Value
  $root = "HKU\$sid"; $mine = $false
  cmd /c "reg query `"$root`" >nul 2>nul"
  if ($LASTEXITCODE -ne 0) {
    cmd /c "reg load HKU\W2StdHive `"$hive`" >nul 2>nul"
    if ($LASTEXITCODE -ne 0) { return @() }
    $root = 'HKU\W2StdHive'; $mine = $true
  }
  $base = "$root\Software\Microsoft\Windows\CurrentVersion\Uninstall"
  $out = @()
  $listed = @(cmd /c "reg query `"$base`" 2>nul" | Where-Object { $_ -like 'HKEY_USERS*' })
  foreach ($k in $listed) {
    $name = $k.Substring($k.LastIndexOf('\') + 1)
    $dn = (cmd /c "reg query `"$k`" /v DisplayName 2>nul" | Where-Object { $_ -match 'DisplayName' } | ForEach-Object { ($_ -split 'REG_SZ\s+', 2)[1] } | Select-Object -First 1)
    $out += [pscustomobject]@{ Key = $name; DisplayName = "$dn" }
  }
  if ($mine) { cmd /c "reg unload HKU\W2StdHive >nul 2>nul" }
  return $out
}
function Std-Check {
  "### standard user"
  $null = Std-Ensure
  "STD_USER=$StdUser IN_ADMINISTRATORS=$(@(Get-LocalGroupMember -Group Administrators | Where-Object { $_.Name -like "*\$StdUser" }).Count -gt 0)"
  $f = "$W\out\std-check.txt"; New-Item -ItemType Directory -Force "$W\out" | Out-Null; Remove-Item $f -ErrorAction SilentlyContinue
  $code = Std-Run ('reg add HKLM\Software\W2StdTest /f > "' + $f + '" 2>&1') 60
  "STD_HKLM_WRITE exit=$code $((Get-Content $f -ErrorAction SilentlyContinue) -join ' ')"
  if (Test-Path 'HKLM:\Software\W2StdTest') { Remove-Item 'HKLM:\Software\W2StdTest' -Force; 'STD_USER_WROTE_HKLM (removed)' }
}
function V {
  param([string[]]$a)
  "### $($a -join ' ')"
  # One pair of output files per call: an app the verifier started keeps the redirected files open, so a shared name could be locked or stale.
  $id = [guid]::NewGuid().ToString('N').Substring(0, 8)
  $o = "$W\out\v-$id.out"; $e = "$W\out\v-$id.err"
  New-Item -ItemType Directory -Force "$W\out" | Out-Null
  $line = 'set SHIFT_WINDOWS_MSI_QA=disposable-vm& set SHIFT_WINDOWS_MSI_RELEASES=' + $env:SHIFT_WINDOWS_MSI_RELEASES + '& set SHIFT_WINDOWS_MSI_JOB_SECS=3600& "' + $Exe + '" ' + $App + ' ' + ($a -join ' ') + ' > "' + $o + '" 2> "' + $e + '"'
  $code = Std-Run $line
  $text = @(Get-Content $o, $e -ErrorAction SilentlyContinue)
  $text
  "EXIT=$code"
  # A step that says nothing of its own result did not run: install, update, launch and uninstall must print PASS <phase>.
  $phase = $a[0]
  $passed = ($phase -notin 'install', 'update', 'launch', 'uninstall') -or (($text -join "`n") -match "PASS $phase ")
  if ($code -ne 0 -or -not $passed) { throw ("STEP_FAILED $($a -join ' ') EXIT=$code PASS_LINE=$passed`n" + ($text -join "`n")) }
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
  # An app that updates itself when it quits (electron-updater, with a newer release out) would start its own setup at the moment it is closed and collide
  # with the launcher's update (the NSIS setup then stops with code 2): such an app is stopped at once, without the quit that would start it ($ForceClose).
  if (-not $ForceClose) { $p | Where-Object { $_.MainWindowHandle -ne 0 } | ForEach-Object { $null = $_.CloseMainWindow() } }
  for ($i = 0; $i -lt 10 -and -not $ForceClose -and @(Get-Process -Name $Proc -ErrorAction SilentlyContinue).Count; $i++) { Start-Sleep 1 }
  $left = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue); if ($left.Count) { $left | Stop-Process -Force }
  # Helper processes the app starts (a server, watchers) are stopped too, or they keep its files open.
  foreach ($n in $Extra) { Get-Process -Name $n -ErrorAction SilentlyContinue | Stop-Process -Force }
  # And whatever still runs from the app's own install folder (a helper the app started under another name): an NSIS setup that finds the folder's
  # programs running stops with code 2 instead of replacing them.
  $installRoot = "$StdLocal\ShiftAnything\apps\$App\"
  Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($installRoot, [StringComparison]::OrdinalIgnoreCase) } | ForEach-Object { "STOPPED_FROM_INSTALL_FOLDER $($_.Name) $($_.Id)"; $_ | Stop-Process -Force }
  "CLOSED $($p.Count) forced=$($left.Count)"
  Start-Sleep 3
}
# Files the app itself created under the user's profile since $Since (name, size, SHA-256), apart from the launcher's own folder and Windows' own.
function AppFiles {
  param([datetime]$Since, [string]$Like, [string[]]$Also = @())
  # Portable apps keep their data beside the program: the wildcard paths in $Also name those files.
  foreach ($a in $Also) { Get-ChildItem -Path $a -File -Force -ErrorAction SilentlyContinue | ForEach-Object { '{0} {1} {2}' -f $_.FullName, $_.Length, (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower() } }
  foreach ($root in $StdRoaming, $StdLocal) {
    Get-ChildItem -LiteralPath $root -Recurse -File -Force -ErrorAction SilentlyContinue |
      Where-Object { $_.FullName -like "*$Like*" -and $_.FullName -notlike '*\ShiftAnything\*' -and $_.FullName -notmatch '\\(Cache|Code Cache|GPUCache|Crashpad|Temp)\\' -and $_.LastWriteTime -ge $Since } |
      ForEach-Object { $h = (Get-FileHash $_.FullName -Algorithm SHA256 -ErrorAction SilentlyContinue).Hash; '{0} {1} {2}' -f $_.FullName, $_.Length, $(if ($h) { $h.ToLower() } else { 'IN_USE' }) }
  }
}
function Check {
  "### check"
  foreach ($x in $Exes) { "EXE_PRESENT $x = $(Test-Path $x)" }
  $mine = @(Std-Uninstall-Keys | Where-Object { $Names -contains $_.DisplayName -or $Names -contains $_.Key })
  "UNINSTALL_ENTRIES_LEFT=$(@(Get-ItemProperty $keys -ErrorAction SilentlyContinue | Where-Object { $Names -contains $_.DisplayName -or ($Prefix -and "$($_.DisplayName)".StartsWith($Prefix)) }).Count + $mine.Count)"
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
  Std-Uninstall-Keys | ForEach-Object { $lines += "HKCU-UNINSTALL $($_.Key)" }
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

# ---- Where the verifier comes from (#430) ----
# The build job wrote "<verifier>.built-from" (the commit the source archive was made from and the SHA-256 of the binary it built); the host put the
# same line in the job as $ExpectBuilt. A job prints it as BUILT-FROM, and stops when the record is missing, when it differs from what the host expects,
# or when the verifier file in use hashes to something else than the record says.
function Built-From {
  $record = "$Exe.built-from"
  if (-not (Test-Path $record)) { throw "BUILT_FROM_MISSING no record of how $Exe was built" }
  $line = (Get-Content $record -Raw).Trim()
  $sha = (Get-FileHash $Exe -Algorithm SHA256).Hash.ToLower()
  if ($line -ne $ExpectBuilt) { throw "BUILT_FROM_MISMATCH the record says [$line], the host expects [$ExpectBuilt]" }
  if ($line -notmatch "launcher-binary-sha256=$sha`$") { throw "BUILT_FROM_MISMATCH $Exe hashes to $sha, not what the record says [$line]" }
  "BUILT-FROM $line"
}
