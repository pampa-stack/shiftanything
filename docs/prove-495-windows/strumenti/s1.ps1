# runner-timeout-secs: 900
$ErrorActionPreference='Stop'; $ProgressPreference='SilentlyContinue'
$W='C:\sq\p495'; New-Item -ItemType Directory -Force $W, "$W\out" | Out-Null
foreach ($f in @(@('w7-common.ps1','w7common.ps1'), @('p495-exeII.exe','launcherII.exe'), @('p495-WebView2Loader.dll','WebView2Loader.dll'), @('p495-uia.ps1','uia.ps1'), @('p495-common.ps1','common.ps1'))) { Invoke-WebRequest "http://10.0.2.2:8765/f/$($f[0])" -OutFile "$W\$($f[1])" -UseBasicParsing }
"II=$((Get-FileHash "$W\launcherII.exe" -Algorithm SHA256).Hash.ToLower())"
. ([scriptblock]::Create([IO.File]::ReadAllText("$W\common.ps1")))
Std-Ensure
"STD_USER_READY $StdUser"
$code = Std-Run 'cmd /c echo profilo' 60; "PROFILE_CODE=$code HOME_EXISTS=$(Test-Path $StdHome)"
# Versione vecchia dalla release ufficiale (download della pagina web), SHA-256 = digest di GitHub.
$zip="$W\singbox-1.28.1.zip"
Invoke-WebRequest 'https://github.com/GUI-for-Cores/GUI.for.SingBox/releases/download/v1.28.1/GUI.for.SingBox-windows-amd64.zip' -OutFile $zip -UseBasicParsing
$h=(Get-FileHash $zip -Algorithm SHA256).Hash.ToLower(); "ZIP_SHA256=$h"
if ($h -ne 'b281ae02d8a83bb5df154de175b110d109ce781750b6f6bd8e66d223bb2331e3') { throw 'SHA_MISMATCH' }
$dest="$L\apps\gui-for-singbox"; New-Item -ItemType Directory -Force "$L\apps" | Out-Null
$tmp="$W\singbox-unpacked"; Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item $dest -Recurse -Force -ErrorAction SilentlyContinue
Expand-Archive $zip $tmp; Move-Item $tmp $dest
$files = @(Get-ChildItem $dest -Recurse -File | % { $_.FullName }); $exe = (Get-ChildItem $dest -File -Filter *.exe | Select-Object -First 1).FullName
$rec = [pscustomobject][ordered]@{ version='1.28.1'; kind='PortableZip'; path=$exe; installed_at=[int64](([DateTimeOffset](Get-Date)).ToUnixTimeSeconds() - 259200); files=$files; needs_root=$false; dirs=@($dest) }
$apps = [pscustomobject]@{}; $apps | Add-Member -NotePropertyName 'gui-for-singbox' -NotePropertyValue $rec
$m = [pscustomobject]@{ apps = $apps }
$nobom = New-Object Text.UTF8Encoding($false)
[IO.File]::WriteAllText("$L\installed.json", ($m | ConvertTo-Json -Depth 8), $nobom)
$gs = [pscustomobject][ordered]@{ kind='zip'; folder=$dest; uninstaller=$null; product_code=$null; tag='v1.28.1'; sha256=$h }
$g = [pscustomobject]@{}; $g | Add-Member -NotePropertyName 'gui-for-singbox' -NotePropertyValue $gs
[IO.File]::WriteAllText("$L\windows-generic.json", ($g | ConvertTo-Json -Depth 8), $nobom)
$ud = "$dest\data"; New-Item -ItemType Directory -Force $ud | Out-Null; "dati utente di prova" | Set-Content "$ud\impostazioni-prova.json"
"USERDATA_SHA256=$((Get-FileHash "$ud\impostazioni-prova.json" -Algorithm SHA256).Hash.ToLower())"
"RECORDS_WRITTEN first_byte=$([int][IO.File]::ReadAllBytes("$L\installed.json")[0])"
