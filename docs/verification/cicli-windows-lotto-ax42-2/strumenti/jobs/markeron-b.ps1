$App = 'markeron'; $Proc = 'markeron'; $Exes = @('C:\Program Files\MarkerOn\markeron.exe'); $Names = @('MarkerOn'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
Close-App
V update, 'v2.35.5'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { $s = Get-AuthenticodeSignature $x; $o = if ($s.SignerCertificate -and $s.SignerCertificate.Subject -match '(?:^|, )O=([^,]+)') { $Matches[1] } else { $null }; "SIGNATURE $x status=$($s.Status) signer=$(if ($o -and $o -ne 'Open Source Developer') { $o } elseif ($s.SignerCertificate) { '(persona fisica, omesso)' } else { 'nessuno' })" } }
V launch
Start-Sleep 25
# MarkerOn lives in the tray and shows nothing until its global shortcut (Ctrl+Shift+D) turns the annotation layer on; Space then shows its toolbar
Add-Type -AssemblyName System.Windows.Forms
[System.Windows.Forms.SendKeys]::SendWait('^+d')
Start-Sleep 3
[System.Windows.Forms.SendKeys]::SendWait(' ')
Start-Sleep 4
"### open new"; Procs
Win
