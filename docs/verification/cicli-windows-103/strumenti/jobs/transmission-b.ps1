$App = 'transmission'; $Proc = 'transmission-qt'; $Exes = @('C:\Program Files\Transmission\transmission-qt.exe'); $Names = @(); $Prefix = 'Transmission '
. C:\sq\w103\common103.ps1
Close-App
V update, '4.1.4'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { Get-AuthenticodeSignature $x | Select-Object Path, Status, @{n='Signer';e={$_.SignerCertificate.Subject}} | Format-List | Out-String -Width 250 } }
V launch
Start-Sleep 25
"### open new"; Procs
Win
