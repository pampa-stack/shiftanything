$App = 'ultimaker-cura'; $Proc = 'UltiMaker-Cura'; $Exes = @('C:\Program Files\UltiMaker Cura 5.13.0\UltiMaker-Cura.exe', 'C:\Program Files\UltiMaker Cura 5.14.0\UltiMaker-Cura.exe'); $Names = @('UltiMaker Cura'); $Prefix = $null
. C:\sq\w103\common103.ps1
Close-App
V update, '5.14.0'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { Get-AuthenticodeSignature $x | Select-Object Path, Status, @{n='Signer';e={$_.SignerCertificate.Subject}} | Format-List | Out-String -Width 250 } }
V launch
Start-Sleep 25
"### open new"; Procs
Win
