$ErrorActionPreference='Stop'
$Exe='C:\sq\w7\measure1.exe'; $ExpectBuilt='@@BUILT@@'
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\w7\w7common.ps1')))
Built-From
Std-Check
$o = "$W\out\measure.out"; $e = "$W\out\measure.err"; Remove-Item $o, $e -ErrorAction SilentlyContinue
$t = Get-Date
$code = Std-Run ('set SHIFT_WINDOWS_MSI_QA=disposable-vm& "' + $Exe + '" @@ROUNDS@@ > "' + $o + '" 2> "' + $e + '"') 1800
"MEASURE_EXIT=$code WALL_SECONDS=$([math]::Round(((Get-Date) - $t).TotalSeconds, 1))"
Get-Content $o, $e -ErrorAction SilentlyContinue
"WHOAMI_GROUPS_ADMIN=$([bool]([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole('Administrators'))  (this job's own token, the agent's)"
Get-PSDrive C | % { "C_USED_GB=$([math]::Round($_.Used/1GB,2))" }
