$r = & {
 $dir='C:\sq\winb\probe'; New-Item -ItemType Directory -Force $dir | Out-Null
 foreach ($tag in @('v0.14','v0.15')) {
  $zip=Join-Path $dir "$tag.zip"; $dst=Join-Path $dir $tag
  & curl.exe -fsSL -o $zip "https://github.com/dail8859/NotepadNext/releases/download/$tag/NotepadNext-$tag-win64.zip"
  "FILE $tag BYTES=$((Get-Item $zip).Length) SHA256=$((Get-FileHash $zip -Algorithm SHA256).Hash.ToLower())"
  Expand-Archive -Path $zip -DestinationPath $dst -Force
  $exe=Join-Path $dst 'NotepadNext.exe'; $v=(Get-Item $exe).VersionInfo
  "EXE $tag FileVersion=$($v.FileVersion) ProductVersion=$($v.ProductVersion)"
 }
} 2>&1 | Out-String -Width 300
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/notepad_probe' -Body ([Text.Encoding]::UTF8.GetBytes($r))
