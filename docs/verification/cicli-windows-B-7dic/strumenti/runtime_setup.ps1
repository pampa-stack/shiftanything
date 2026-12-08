$r = & {
 $file='C:\sq\winb\vc_redist.x64.exe'
 & curl.exe -fsSL -o $file https://aka.ms/vc14/vc_redist.x64.exe
 "FILE BYTES=$((Get-Item $file).Length) SHA256=$((Get-FileHash $file -Algorithm SHA256).Hash.ToLower()) VERSION=$((Get-Item $file).VersionInfo.FileVersion)"
 $sig=Get-AuthenticodeSignature $file; "SIGNATURE=$($sig.Status)"
 if ($sig.Status -ne 'Valid') { throw 'signature invalid' }
 $p=Start-Process $file -ArgumentList @('/install','/quiet','/norestart') -Wait -PassThru
 "INSTALL_EXIT=$($p.ExitCode) VCRUNTIME=$(Test-Path C:\Windows\System32\vcruntime140.dll) MSVCP=$(Test-Path C:\Windows\System32\msvcp140.dll)"
} 2>&1 | Out-String -Width 300
Invoke-RestMethod -Method Post -Uri 'http://10.0.2.2:18728/runtime_setup' -Body ([Text.Encoding]::UTF8.GetBytes($r))
