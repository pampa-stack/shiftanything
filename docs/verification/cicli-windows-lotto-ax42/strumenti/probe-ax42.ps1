# Probe one official MSI in the disposable VM: measure it, read its identity, install it, read what
# Windows registers, remove it. Usage: & probe-ax42.ps1 <id> <url> <name> [install]
param([string]$Id, [string]$Tag, [string]$Url, [string]$Name, [switch]$Install)
$ErrorActionPreference = 'Continue'
$dir = "C:\sq\wax\probe\$Id\$($Tag -replace "[^A-Za-z0-9._-]", "_")"; New-Item -ItemType Directory -Force $dir | Out-Null
$f = Join-Path $dir $Name
if (-not (Test-Path $f)) { & curl.exe -fsSL -o $f $Url; "CURL_EXIT=$LASTEXITCODE" }
"FILE $Name bytes=$((Get-Item $f).Length) sha256=$((Get-FileHash $f -Algorithm SHA256).Hash.ToLower())"
try {
  $wi = New-Object -ComObject WindowsInstaller.Installer
  $db = $wi.GetType().InvokeMember('OpenDatabase', 'InvokeMethod', $null, $wi, @([string]$f, [int]0))
  $view = $db.GetType().InvokeMember('OpenView', 'InvokeMethod', $null, $db, @([string]"SELECT Property, Value FROM Property"))
  $view.GetType().InvokeMember('Execute', 'InvokeMethod', $null, $view, $null) | Out-Null
  while ($rec = $view.GetType().InvokeMember('Fetch', 'InvokeMethod', $null, $view, $null)) {
    $p = $rec.GetType().InvokeMember('StringData', 'GetProperty', $null, $rec, @([int]1))
    if ($p -in 'ProductName','Manufacturer','ProductVersion','ProductCode','UpgradeCode','ALLUSERS','MSIINSTALLPERUSER','ARPSYSTEMCOMPONENT') {
      "PROP $p=$($rec.GetType().InvokeMember('StringData', 'GetProperty', $null, $rec, @([int]2)))"
    }
  }
  [System.Runtime.InteropServices.Marshal]::ReleaseComObject($view) | Out-Null; [System.Runtime.InteropServices.Marshal]::ReleaseComObject($db) | Out-Null
} catch { "PROP_READ_FAILED $($_.Exception.Message)" }
if (-not $Install) { return }
$keys = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*','HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
$before = @(Get-ItemProperty $keys -ErrorAction SilentlyContinue | ForEach-Object { $_.PSPath })
$pf = @(Get-ChildItem 'C:\Program Files', 'C:\Program Files (x86)', "$env:LOCALAPPDATA\Programs" -Directory -ErrorAction SilentlyContinue | ForEach-Object FullName)
$log = Join-Path $dir 'install.log'
$p = Start-Process msiexec.exe -ArgumentList @('/i', "`"$f`"", '/qn', '/norestart', 'ALLUSERS=1', '/l*v', "`"$log`"") -Wait -PassThru
"MSIEXEC_INSTALL_EXIT=$($p.ExitCode)"
$new = @(Get-ItemProperty $keys -ErrorAction SilentlyContinue | Where-Object { $before -notcontains $_.PSPath })
foreach ($k in $new) { "REG $($k.PSChildName) | DisplayName=$($k.DisplayName) | Publisher=$($k.Publisher) | DisplayVersion=$($k.DisplayVersion) | InstallLocation=$($k.InstallLocation) | WindowsInstaller=$($k.WindowsInstaller) | SystemComponent=$($k.SystemComponent)" }
$pf2 = @(Get-ChildItem 'C:\Program Files', 'C:\Program Files (x86)', "$env:LOCALAPPDATA\Programs" -Directory -ErrorAction SilentlyContinue | ForEach-Object FullName)
foreach ($d in ($pf2 | Where-Object { $pf -notcontains $_ })) {
  "NEWDIR $d"
  Get-ChildItem $d -Recurse -Filter *.exe -ErrorAction SilentlyContinue | Select-Object -First 12 | ForEach-Object { "EXE $($_.FullName.Substring($d.Length+1)) FileVersion=$($_.VersionInfo.FileVersion) Signed=$((Get-AuthenticodeSignature $_.FullName).Status)" }
}
Get-ChildItem "$env:PUBLIC\Desktop", "$env:ProgramData\Microsoft\Windows\Start Menu\Programs" -Recurse -Filter *.lnk -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -gt (Get-Date).AddMinutes(-5) } | ForEach-Object { $s = (New-Object -ComObject WScript.Shell).CreateShortcut($_.FullName); "LNK $($_.Name) -> $($s.TargetPath)" }
foreach ($k in $new) {
  if ($k.PSChildName -match '^\{') {
    $u = Start-Process msiexec.exe -ArgumentList @('/x', $k.PSChildName, '/qn', '/norestart') -Wait -PassThru
    "MSIEXEC_REMOVE $($k.PSChildName) EXIT=$($u.ExitCode)"
  }
}
"LEFT $(@(Get-ItemProperty $keys -ErrorAction SilentlyContinue | Where-Object { $before -notcontains $_.PSPath }).Count) uninstall records"
