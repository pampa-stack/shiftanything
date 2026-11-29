$App = 'limusic'; $Proc = 'limusic-app'; $Exes = @('C:\Program Files\limusic\limusic-app.exe'); $Names = @('limusic'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
Close-App
V update, 'v1.4.1'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { Get-AuthenticodeSignature $x | Select-Object Path, Status, @{n='Signer';e={$_.SignerCertificate.Subject}} | Format-List | Out-String -Width 250 } }
V launch
Start-Sleep 25
"### open new"; Procs
Win
