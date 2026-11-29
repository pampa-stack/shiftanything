$App = 'open-dronelog'; $Proc = 'open-dronelog'; $Exes = @('C:\Program Files\Open DroneLog\open-dronelog.exe'); $Names = @('Open DroneLog'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
Close-App
V update, '3.4.0'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { $s = Get-AuthenticodeSignature $x; $o = if ($s.SignerCertificate -and $s.SignerCertificate.Subject -match '(?:^|, )O=([^,]+)') { $Matches[1] } else { $null }; "SIGNATURE $x status=$($s.Status) signer=$(if ($o -and $o -ne 'Open Source Developer') { $o } elseif ($s.SignerCertificate) { '(persona fisica, omesso)' } else { 'nessuno' })" } }
V launch
Start-Sleep 25
"### open new"; Procs
Win
