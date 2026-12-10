$r = & {
 Add-Type -AssemblyName System.IO.Compression.FileSystem
 $dir='C:\sq\winb\pixel'; New-Item -ItemType Directory -Force $dir | Out-Null
 foreach ($tag in @('v1.2.3','v1.2.4')) {
  $zip=Join-Path $dir "$tag.zip"; $exe=Join-Path $dir "$tag.exe"
  & curl.exe -fsSL -o $zip "https://github.com/Orama-Interactive/Pixelorama/releases/download/$tag/Pixelorama-Windows-64bit.zip"
  "FILE $tag BYTES=$((Get-Item $zip).Length) SHA256=$((Get-FileHash $zip -Algorithm SHA256).Hash.ToLower())"
  $z=[IO.Compression.ZipFile]::OpenRead($zip); $e=$z.GetEntry('Pixelorama-Windows-64bit/Pixelorama.exe'); [IO.Compression.ZipFileExtensions]::ExtractToFile($e,$exe,$true); $z.Dispose()
  $info=(Get-Item $exe).VersionInfo
  "EXE $tag FileVersion=$($info.FileVersion) ProductVersion=$($info.ProductVersion)"
 }
} 2>&1 | Out-String -Width 300
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/pixel_probe' -Body ([Text.Encoding]::UTF8.GetBytes($r))
