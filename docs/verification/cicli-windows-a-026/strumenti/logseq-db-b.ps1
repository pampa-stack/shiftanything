$ErrorActionPreference='Stop'
$App='logseq-db'; $Proc='Logseq'; $Exes=@(); $Names=@('Logseq DB'); $Prefix=$null
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\ct025\common.ps1')))
$exe='C:\sq\ct026-third\src\target\x86_64-pc-windows-msvc\release\examples\verify_logseq_db_windows.exe'
$env:SHIFT_WINDOWS_MSI_RELEASES='C:\sq\ct026-third\releases'
$env:APPDATA='C:\sq\ct026-third\profile-logseq'
$marker='C:\sq\ct026-third\profile-logseq\electron\shift-synthetic-data.txt'
$own='C:\Users\Administrator\AppData\Local\ShiftAnything\apps\logseq-db\Logseq.exe'
$p=@(Get-Process -Name Logseq -ErrorAction SilentlyContinue)
if (@($p | Where-Object { $_.Path -ne $own }).Count) { throw 'another Logseq process exists outside the installed path' }
$p | Stop-Process -Force
"CLOSED_OWN=$($p.Count)"
Start-Sleep 3
V update, '2.0.4'
V launch
Start-Sleep 25
Procs
Win
