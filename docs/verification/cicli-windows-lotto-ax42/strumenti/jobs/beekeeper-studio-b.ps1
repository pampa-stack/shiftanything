$App = 'beekeeper-studio'; $Proc = 'Beekeeper Studio'; $Exes = @('C:\Program Files\Beekeeper Studio\Beekeeper Studio.exe'); $Names = @('Beekeeper Studio'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
Close-App
V update, 'v6.3.3'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { Get-AuthenticodeSignature $x | Select-Object Path, Status, @{n='Signer';e={$_.SignerCertificate.Subject}} | Format-List | Out-String -Width 250 } }
V launch
Start-Sleep 25
"### open new"; Procs
Win
