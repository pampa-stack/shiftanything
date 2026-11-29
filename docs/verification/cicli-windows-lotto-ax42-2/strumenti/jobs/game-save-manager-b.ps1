$App = 'game-save-manager'; $Proc = 'rgsm'; $Exes = @('C:\Program Files\RGSM\rgsm.exe'); $Names = @('RGSM'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
Close-App
V update, 'v1.8.0'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { Get-AuthenticodeSignature $x | Select-Object Path, Status, @{n='Signer';e={$_.SignerCertificate.Subject}} | Format-List | Out-String -Width 250 } }
V launch
Start-Sleep 25
"### open new"; Procs
Win
