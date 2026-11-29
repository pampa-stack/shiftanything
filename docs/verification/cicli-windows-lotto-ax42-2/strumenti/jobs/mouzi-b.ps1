$App = 'mouzi'; $Proc = 'mouzi'; $Exes = @('C:\Program Files\Mouzi\mouzi.exe'); $Names = @('Mouzi'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
Close-App
V update, 'v0.2.1'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { Get-AuthenticodeSignature $x | Select-Object Path, Status, @{n='Signer';e={$_.SignerCertificate.Subject}} | Format-List | Out-String -Width 250 } }
V launch
Start-Sleep 25
"### open new"; Procs
Win
