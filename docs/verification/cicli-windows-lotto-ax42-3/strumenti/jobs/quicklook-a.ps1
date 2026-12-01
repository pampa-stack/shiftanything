$App = 'quicklook'; $Proc = 'QuickLook'; $Exes = @('C:\Program Files (x86)\QuickLook\QuickLook.exe'); $Names = @('QuickLook'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, '4.5.0'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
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
"### open old"; Procs
Win
