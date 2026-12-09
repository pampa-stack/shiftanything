$ErrorActionPreference = 'Continue'
$relay = 'http://10.0.2.2:8765'
$local = [Environment]::GetFolderPath('LocalApplicationData')
$exe = Join-Path $local 'ShiftAnything\ShiftAnything.exe'
$build = 'C:\sq\nsis0271-40d15932-20261209093338\checkout\target\x86_64-pc-windows-msvc\release\ShiftAnything.exe'
"UTC_GUEST=$([DateTime]::UtcNow.ToString('s'))Z"
"EXEVERSION=$((Get-Item $exe).VersionInfo.ProductVersion)"
$hi = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
$hb = if (Test-Path -LiteralPath $build) { (Get-FileHash -LiteralPath $build -Algorithm SHA256).Hash.ToLowerInvariant() } else { 'build-assente' }
"EXESHA256=$hi BUILDSHA256=$hb EQUAL=$($hi -eq $hb)"
Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -eq 'ShiftAnything' } | ForEach-Object { "DISPLAYNAME=$($_.DisplayName)"; "DISPLAYVERSION=$($_.DisplayVersion)"; "INSTALLLOCATION=$($_.InstallLocation)" }
Get-Process -Name ShiftAnything -ErrorAction SilentlyContinue | ForEach-Object { "PROCESS=$($_.Id) START=$($_.StartTime.ToUniversalTime().ToString('s'))Z WINDOW=$($_.MainWindowTitle) PATH=$($_.Path)" }
$snap = Join-Path $local 'ShiftAnything\automation\snapshot.json'
if (Test-Path -LiteralPath $snap) { $j = Get-Content -LiteralPath $snap -Raw | ConvertFrom-Json; "LAUNCHER_UPDATE=$($j.launcher_update | ConvertTo-Json -Compress -Depth 5)" } else { "SNAPSHOT_ASSENTE=$snap" }
"END"
