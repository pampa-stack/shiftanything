$App = 'quicklook'; $Proc = 'QuickLook'; $Exes = @('C:\Program Files (x86)\QuickLook\QuickLook.exe'); $Names = @('QuickLook'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
Close-App
V update, '4.6.0'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { $s = Get-AuthenticodeSignature $x; $o = if ($s.SignerCertificate -and $s.SignerCertificate.Subject -match '(?:^|, )O=([^,]+)') { $Matches[1] } else { $null }; "SIGNATURE $x status=$($s.Status) signer=$(if ($o -and $o -ne 'Open Source Developer') { $o } elseif ($s.SignerCertificate) { '(persona fisica, omesso)' } else { 'nessuno' })" } }
V launch
Start-Sleep 25
# QuickLook lives in the tray: open Explorer on the job folder, select the first file and press Space for its preview window
Add-Type -AssemblyName System.Windows.Forms
$qlsh = New-Object -ComObject Shell.Application
$qlexp = $qlsh.Explore("C:\sq\wax")
Start-Sleep 4
$qlw = @($qlsh.Windows() | Where-Object { $_.LocationURL -like "*wax*" })
if ($qlw.Count) {
  $qldoc = $qlw[0].Document
  $qlitem = $qldoc.Folder.Items().Item(0)
  $qldoc.SelectItem($qlitem, 1)
  Start-Sleep 2
  [System.Windows.Forms.SendKeys]::SendWait(" ")
}

Start-Sleep 4
"### open new"; Procs
Win
