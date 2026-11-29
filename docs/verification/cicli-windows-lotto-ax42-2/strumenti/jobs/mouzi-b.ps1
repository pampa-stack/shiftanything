$App = 'mouzi'; $Proc = 'mouzi'; $Exes = @('C:\Program Files\Mouzi\mouzi.exe'); $Names = @('Mouzi'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
Close-App
V update, 'v0.2.1'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { $s = Get-AuthenticodeSignature $x; $o = if ($s.SignerCertificate -and $s.SignerCertificate.Subject -match '(?:^|, )O=([^,]+)') { $Matches[1] } else { $null }; "SIGNATURE $x status=$($s.Status) signer=$(if ($o -and $o -ne 'Open Source Developer') { $o } elseif ($s.SignerCertificate) { '(persona fisica, omesso)' } else { 'nessuno' })" } }
# the app shows its settings window only on a first start: take its configuration away before each open
Remove-Item -Recurse -Force "$env:APPDATA\mouzi", "$env:LOCALAPPDATA\cc.mouzi.app" -ErrorAction SilentlyContinue
V launch
Start-Sleep 25
"### open new"; Procs
Win
