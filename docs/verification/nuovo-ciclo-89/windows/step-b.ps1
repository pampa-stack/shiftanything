Close-App
V update, v0.20.0
"### signature"; Get-AuthenticodeSignature 'C:\Program Files\ArtCraft\GridCraft\gridcraft.exe' | Select-Object Status, @{n='Signer';e={$_.SignerCertificate.Subject}} | Format-List | Out-String -Width 200
V launch
Start-Sleep 25
"### open new"; Procs
