$App = 'frpc-desktop'; $Proc = 'frpc-desktop'; $Exes = @('C:\Program Files\Frpc-Desktop\frpc-desktop.exe'); $Names = @('Frpc-Desktop'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
Close-App
V update, 'v2.0.3'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { $s = Get-AuthenticodeSignature $x; $o = if ($s.SignerCertificate -and $s.SignerCertificate.Subject -match '(?:^|, )O=([^,]+)') { $Matches[1] } else { $null }; "SIGNATURE $x status=$($s.Status) signer=$(if ($o -and $o -ne 'Open Source Developer') { $o } elseif ($s.SignerCertificate) { '(persona fisica, omesso)' } else { 'nessuno' })" } }
V launch
Start-Sleep 25
"### open new"; Procs
Win
