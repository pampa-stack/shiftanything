$r = & {
 $dir='C:\sq\winb\ruffle'; New-Item -ItemType Directory -Force $dir | Out-Null
 foreach ($v in @('0.7.1','0.8.0')) {
  $zip=Join-Path $dir "$v.zip"; $dst=Join-Path $dir $v
  & curl.exe -fsSL -o $zip "https://github.com/ruffle-rs/ruffle/releases/download/v$v/ruffle-$v-windows-x86_64.zip"
  "FILE $v BYTES=$((Get-Item $zip).Length) SHA256=$((Get-FileHash $zip -Algorithm SHA256).Hash.ToLower())"
  Expand-Archive -Path $zip -DestinationPath $dst -Force
  $exe=Join-Path $dst 'ruffle.exe'; $info=(Get-Item $exe).VersionInfo
  "EXE $v FileVersion=$($info.FileVersion) ProductVersion=$($info.ProductVersion)"
 }
} 2>&1 | Out-String -Width 300
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/ruffle_probe' -Body ([Text.Encoding]::UTF8.GetBytes($r))
