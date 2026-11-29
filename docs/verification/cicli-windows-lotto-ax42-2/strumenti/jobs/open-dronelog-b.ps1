$App = 'open-dronelog'; $Proc = 'open-dronelog'; $Exes = @('C:\Program Files\Open DroneLog\open-dronelog.exe'); $Names = @('Open DroneLog'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
Close-App
V update, '3.4.0'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { Get-AuthenticodeSignature $x | Select-Object Path, Status, @{n='Signer';e={$_.SignerCertificate.Subject}} | Format-List | Out-String -Width 250 } }
V launch
Start-Sleep 25
"### open new"; Procs
Win
