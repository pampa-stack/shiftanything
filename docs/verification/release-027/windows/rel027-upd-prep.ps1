$ErrorActionPreference = 'Stop'
# The runner keeps environment changes of earlier jobs: start from the real user folders and no test variables.
"ENV_BEFORE: " + ((Get-ChildItem env: | Where-Object { $_.Name -match '^(SHIFT|TAURI|LOCALAPPDATA|APPDATA|USERPROFILE|HOME|XDG|TEMP|TMP)' } | ForEach-Object { "$($_.Name)=$($_.Value)" }) -join '; ')
$env:LOCALAPPDATA = [Environment]::GetFolderPath('LocalApplicationData')
$env:APPDATA = [Environment]::GetFolderPath('ApplicationData')
foreach ($v in @(Get-ChildItem env: | Where-Object { $_.Name -match '^(SHIFT|TAURI|XDG)' })) { Remove-Item -LiteralPath "env:$($v.Name)" }
"LOCALAPPDATA=$env:LOCALAPPDATA APPDATA=$env:APPDATA"
$relay = 'http://10.0.2.2:8765'
$work = "C:\sq\upd027-$(Get-Date -Format yyyyMMddHHmmss)"
New-Item -ItemType Directory -Path $work | Out-Null
$setup026 = Join-Path $work 'ShiftAnything-0.26.0-windows-x64-setup.exe'
$url = 'https://github.com/pampa-stack/shiftanything/releases/download/v0.26.0/ShiftAnything-0.26.0-windows-x64-setup.exe'
& curl.exe -fsSL -o $setup026 $url
if ($LASTEXITCODE -ne 0) { throw 'SETUP026_DOWNLOAD_FAILED' }
$h = (Get-FileHash -LiteralPath $setup026 -Algorithm SHA256).Hash.ToLowerInvariant()
if ($h -ne 'a37a06035c3b8fd34299dd1a6c1a41f3ac26533f580962af6bcecf9297437128') { throw "SETUP026_HASH_MISMATCH $h" }
"SETUP026 sha256=$h size=$((Get-Item $setup026).Length)"
$manifest = & curl.exe -fsSL "https://github.com/pampa-stack/shiftanything/releases/latest/download/latest.json?x=$([DateTimeOffset]::UtcNow.ToUnixTimeSeconds())" | Out-String
"MANIFEST_VERSION=$(($manifest | ConvertFrom-Json).version)"

function Close-ShiftApp {
  foreach ($p in @(Get-Process -Name ShiftAnything -ErrorAction SilentlyContinue)) {
    "CLOSE pid=$($p.Id) path=$($p.Path)"
    Stop-Process -Id $p.Id -Force
  }
  Start-Sleep -Seconds 2
}
function Show-Installed {
  foreach ($root in 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*') {
    Get-ItemProperty $root -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -eq 'ShiftAnything' } | ForEach-Object {
      "DISPLAYNAME=$($_.DisplayName)"; "DISPLAYVERSION=$($_.DisplayVersion)"; "INSTALLLOCATION=$($_.InstallLocation)"
    }
  }
}
"BEFORE_INSTALL:"; Show-Installed
Close-ShiftApp
$inst = Start-Process -FilePath $setup026 -ArgumentList '/S' -PassThru -Wait
"INSTALL026 exit=$($inst.ExitCode)"
if ($inst.ExitCode -ne 0) { throw 'INSTALL026_FAILED' }
"AFTER_INSTALL:"; Show-Installed
$exe = Join-Path $env:LOCALAPPDATA 'ShiftAnything\ShiftAnything.exe'
"EXEVERSION=$((Get-Item $exe).VersionInfo.ProductVersion)"
"EXESHA256=$((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant())"
Close-ShiftApp
$app = Start-Process -FilePath $exe -PassThru
"STARTED pid=$($app.Id)"
Start-Sleep -Seconds 75
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class U027w { [StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, Ri, B; }
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h); }
'@
$p = Get-Process -Name ShiftAnything | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
"PROCESS=$($p.Id) WINDOW=$($p.MainWindowTitle) PATH=$($p.Path)"
[U027w]::SetForegroundWindow($p.MainWindowHandle) | Out-Null
Start-Sleep -Seconds 2
$r = New-Object U027w+R; [U027w]::GetWindowRect($p.MainWindowHandle, [ref]$r) | Out-Null
$screen = [Windows.Forms.Screen]::PrimaryScreen.Bounds
"SCREEN=$($screen.Width)x$($screen.Height) WINDOWRECT=$($r.L),$($r.T),$($r.Ri),$($r.B)"
$w = $r.Ri - $r.L; $hgt = $r.B - $r.T
$bmp = New-Object Drawing.Bitmap $w, $hgt
$g = [Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($r.L, $r.T, 0, 0, $bmp.Size)
$png = Join-Path $work 'before.png'; $bmp.Save($png, [Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $bmp.Dispose()
& curl.exe -fsS -X PUT --data-binary "@$png" "$relay/up/rel027-upd-before.png"
$snap = Get-ChildItem -Path $env:LOCALAPPDATA, $env:APPDATA -Recurse -Filter snapshot.json -ErrorAction SilentlyContinue | Where-Object { $_.FullName -like '*automation*' } | Select-Object -First 1
"SNAPSHOT=$($snap.FullName)"
if ($snap) { $j = Get-Content $snap.FullName -Raw | ConvertFrom-Json; "LAUNCHER_UPDATE=$($j.launcher_update | ConvertTo-Json -Compress -Depth 5)" }
"WORK=$work"
"UTC=$([DateTime]::UtcNow.ToString('s'))Z"
