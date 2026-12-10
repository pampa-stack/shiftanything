$r = & {
 Add-Type -AssemblyName System.IO.Compression.FileSystem
 $dir='C:\sq\winb\peazip'; New-Item -ItemType Directory -Force $dir | Out-Null
 foreach ($v in @('11.4.0','11.5.0')) {
  $zip=Join-Path $dir "$v.zip"; $exe=Join-Path $dir "$v.exe"
  & curl.exe -fsSL -o $zip "https://github.com/peazip/PeaZip/releases/download/$v/peazip_portable-$v.WIN64.zip"
  "FILE $v BYTES=$((Get-Item $zip).Length) SHA256=$((Get-FileHash $zip -Algorithm SHA256).Hash.ToLower())"
  $z=[IO.Compression.ZipFile]::OpenRead($zip); $e=$z.GetEntry("peazip_portable-$v.WIN64/peazip.exe"); [IO.Compression.ZipFileExtensions]::ExtractToFile($e,$exe,$true); $z.Dispose()
  $info=(Get-Item $exe).VersionInfo
  "EXE $v FileVersion=$($info.FileVersion) ProductVersion=$($info.ProductVersion)"
 }
} 2>&1 | Out-String -Width 300
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/peazip_probe' -Body ([Text.Encoding]::UTF8.GetBytes($r))
