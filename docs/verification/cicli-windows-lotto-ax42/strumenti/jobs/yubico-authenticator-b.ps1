$App = 'yubico-authenticator'; $Proc = 'authenticator'; $Exes = @('C:\Program Files\Yubico\Yubico Authenticator\authenticator.exe'); $Names = @('Yubico Authenticator'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
Close-App
V update, '7.5.1'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { Get-AuthenticodeSignature $x | Select-Object Path, Status, @{n='Signer';e={$_.SignerCertificate.Subject}} | Format-List | Out-String -Width 250 } }
V launch
Start-Sleep 25
"### open new"; Procs
Win
