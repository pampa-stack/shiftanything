$env:SHIFT_WINDOWS_MSI_QA = 'disposable-vm'
$env:SHIFT_WINDOWS_MSI_RELEASES = 'C:\sq\w89\releases'
$exe = 'C:\sq\w89\target\x86_64-pc-windows-msvc\release\examples\shift89_windows_msi.exe'
$marker = "$env:APPDATA\ShiftQa89\gridcraft.txt"
# Output goes to files, not a pipe: an app the launcher opens must not hold this job's pipe open.
function V {
  param([string[]]$a)
  "### $($a -join ' ')"
  $o = 'C:\sq\w89\out\v.out'; $e = 'C:\sq\w89\out\v.err'
  $p = Start-Process -FilePath $exe -ArgumentList (@('gridcraft') + $a) -RedirectStandardOutput $o -RedirectStandardError $e -NoNewWindow -PassThru
  $null = $p.Handle; $p.WaitForExit()
  Get-Content $o, $e
  "EXIT=$($p.ExitCode)"
}
function Procs { Get-Process gridcraft -ErrorAction SilentlyContinue | Select-Object Name, Id, MainWindowTitle, @{n='FileVersion';e={$_.MainModule.FileVersionInfo.FileVersion}} | Format-Table -AutoSize | Out-String -Width 200 }
function Close-App { "### kill"; Procs; $p = @(Get-Process gridcraft -ErrorAction SilentlyContinue); if ($p.Count) { $p | Stop-Process -Force }; "KILLED $($p.Count)"; Start-Sleep 3 }
