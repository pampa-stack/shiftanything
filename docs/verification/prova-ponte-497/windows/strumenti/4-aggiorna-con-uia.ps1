# runner-timeout-secs: 900
$ProgressPreference='SilentlyContinue'; $W='C:\sq\w7'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$Exe='x'; $ExpectBuilt='x'; $App='x'; $Proc='ShiftAnything'; $Exes=@(); $Names=@(); $Prefix=$null; $Extra=@(); $Like='x'; $ForceClose=$false; $Also=@()
. ([scriptblock]::Create([IO.File]::ReadAllText("$W\w7common.ps1")))
$exe = 'C:\Users\W7Std\AppData\Local\ShiftAnything\ShiftAnything.exe'
function State { $ps = @(Get-Process ShiftAnything -ErrorAction SilentlyContinue); "t=$([int]((Get-Date)-$t0).TotalSeconds)s exe_version=$((Get-Item $exe).VersionInfo.FileVersion) procs=" + (($ps | % { "$($_.Id):v$($_.MainModule.FileVersionInfo.FileVersion)" }) -join ',') + " setup_running=$(@(Get-Process -ErrorAction SilentlyContinue | ? { $_.Name -match 'setup|ShiftAnything-' }).Count)" }
$t0 = Get-Date
"BEFORE $(State)"
$A = [System.Windows.Automation.AutomationElement]; $PC = [System.Windows.Automation.PropertyCondition]
$p = Get-Process ShiftAnything | Select-Object -First 1
$root = $A::FromHandle($p.MainWindowHandle)
$cond = New-Object System.Windows.Automation.AndCondition((New-Object $PC($A::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)), (New-Object $PC($A::NameProperty, 'Install')))
$btn = $root.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $cond)
if (-not $btn) { throw 'NO_INSTALL_BUTTON' }
"INVOKE Install button (UI Automation InvokePattern, no mouse) at $(Get-Date -Format o)"
$btn.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
$t0 = Get-Date
$shots = 0
for ($i = 0; $i -lt 40; $i++) {
  Start-Sleep 8
  "$(State)"
  if ($i -in 1, 5) { $null = Win; Shot "p497-up$i.png" }
}
