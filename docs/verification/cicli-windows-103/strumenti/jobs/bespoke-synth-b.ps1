$App = 'bespoke-synth'; $Proc = 'BespokeSynth'; $Exes = @('C:\Program Files\BespokeSynth\BespokeSynth.exe'); $Names = @('Bespoke Synth'); $Prefix = $null
. C:\sq\w103\common103.ps1
Close-App
V update, 'v1.3.0'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { Get-AuthenticodeSignature $x | Select-Object Path, Status, @{n='Signer';e={$_.SignerCertificate.Subject}} | Format-List | Out-String -Width 250 } }
V launch
Start-Sleep 25
"### open new"; Procs
Win
