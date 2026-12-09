# runner-timeout-secs: 60
# Writes the marker that the other scripts require. Run once by hand, only in VM A (the machine name is checked here too).
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3') { throw 'NOT_VM_A: refusing to write the marker' }
New-Item -ItemType Directory -Force C:\sq | Out-Null
Set-Content -LiteralPath 'C:\sq\vm-a.txt' -Value 'shift-vm-a DESKTOP-36VK9R3' -Encoding ASCII
'MARKER_WRITTEN ' + (Get-Content -LiteralPath 'C:\sq\vm-a.txt' -Raw).Trim()
