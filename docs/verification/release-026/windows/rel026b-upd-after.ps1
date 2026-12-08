$ErrorActionPreference = 'Stop'
$relay = 'http://10.0.2.2:8765'
$env:LOCALAPPDATA = [Environment]::GetFolderPath('LocalApplicationData')
$exe = Join-Path $env:LOCALAPPDATA 'ShiftAnything\ShiftAnything.exe'
$build = 'C:\sq\nsis026b-a13ec7cf-20261208060217\checkout\target\x86_64-pc-windows-msvc\release\ShiftAnything.exe'
$ver = ''
for ($i = 0; $i -lt 36; $i++) {
  $reg = Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -eq 'ShiftAnything' } | Select-Object -First 1
  $ver = $reg.DisplayVersion
  $p = Get-Process -Name ShiftAnything -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
  if ($ver -eq '0.26.0' -and $p) { break }
  Start-Sleep -Seconds 5
}
"DISPLAYNAME=$($reg.DisplayName)"; "DISPLAYVERSION=$ver"; "INSTALLLOCATION=$($reg.InstallLocation)"
"EXEVERSION=$((Get-Item $exe).VersionInfo.ProductVersion)"
$hi = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant(); $hb = (Get-FileHash -LiteralPath $build -Algorithm SHA256).Hash.ToLowerInvariant()
"EXESHA256=$hi BUILDSHA256=$hb EQUAL=$($hi -eq $hb)"
$t = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($exe))
"PUBKEY_NEW_PRESENT=$($t.Contains('dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDlCRUFEQTZBMUY1OTcxQ0MKUldUTWNWa2ZhdHJxbTBJSTNoM1dPakxrRk9hUGRoWVVQY21zTWZrcVY0TVdwVWxhOVJIZkw5STUK')) PUBKEY_OLD_PRESENT=$($t.Contains('dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDI1MDdBRkEwNTc5MEM5RkIKUldUN3laQlhvSzhISlhpRzFtNE9LMldqaUJvTnAvY0hSd2ZoajhqUHRqMlhSMFdrcmFjVWZKejIK'))"
Start-Sleep -Seconds 20
$p = Get-Process -Name ShiftAnything | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
"PROCESS=$($p.Id) WINDOW=$($p.MainWindowTitle) PATH=$($p.Path)"
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
[U026w]::SetForegroundWindow($p.MainWindowHandle) | Out-Null
Start-Sleep -Seconds 2
$r = New-Object U026w+R; [U026w]::GetWindowRect($p.MainWindowHandle, [ref]$r) | Out-Null
"WINDOWRECT=$($r.L),$($r.T),$($r.Ri),$($r.B)"
$bmp = New-Object Drawing.Bitmap ($r.Ri - $r.L), ($r.B - $r.T)
$g = [Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($r.L, $r.T, 0, 0, $bmp.Size)
$png = 'C:\sq\upd026-20261208062641\after.png'; $bmp.Save($png, [Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $bmp.Dispose()
& curl.exe -fsS -X PUT --data-binary "@$png" "$relay/up/rel026b-upd-after.png"
$j = Get-Content (Join-Path $env:LOCALAPPDATA 'ShiftAnything\automation\snapshot.json') -Raw | ConvertFrom-Json
"LAUNCHER_UPDATE=$($j.launcher_update | ConvertTo-Json -Compress -Depth 5)"
"UTC_GUEST=$([DateTime]::UtcNow.ToString('s'))Z"
