# runner-timeout-secs: 600
$W='C:\sq\w7'; Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$Exe='x'; $ExpectBuilt='x'; $App='x'; $Proc='ShiftAnything'; $Exes=@(); $Names=@(); $Prefix=$null; $Extra=@(); $Like='x'; $ForceClose=$false; $Also=@()
. ([scriptblock]::Create([IO.File]::ReadAllText("$W\w7common.ps1")))
$exe = 'C:\Users\W7Std\AppData\Local\ShiftAnything\ShiftAnything.exe'
"FILE_VERSION=$((Get-Item $exe).VersionInfo.FileVersion) PRODUCT_VERSION=$((Get-Item $exe).VersionInfo.ProductVersion) EXE_SHA256=$((Get-FileHash $exe -Algorithm SHA256).Hash.ToLower())"
$ps = @(Get-Process ShiftAnything); $ps | % { "PROC $($_.Id) started=$($_.StartTime.ToString('o')) v=$($_.MainModule.FileVersionInfo.FileVersion) user-session=$($_.SessionId)" }
"NOW $(Get-Date -Format o)"
$sid=(Get-LocalUser W7Std).SID.Value; cmd /c "reg query HKU\$sid >nul 2>nul"; $loaded=$false
if ($LASTEXITCODE -ne 0) { cmd /c "reg load HKU\W7Std C:\Users\W7Std\NTUSER.DAT >nul 2>nul"; $root='HKU\W7Std'; $loaded=$true } else { $root="HKU\$sid" }
cmd /c "reg query `"$root\Software\Microsoft\Windows\CurrentVersion\Uninstall\ShiftAnything`" /v DisplayVersion 2>&1"
if ($loaded) { [gc]::Collect(); cmd /c "reg unload HKU\W7Std >nul 2>nul" }
$A = [System.Windows.Automation.AutomationElement]; $PC = [System.Windows.Automation.PropertyCondition]
$root = $A::FromHandle($ps[0].MainWindowHandle)
$null = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, (New-Object $PC($A::ControlTypeProperty, [System.Windows.Automation.ControlType]::Text)))
$btn = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, (New-Object System.Windows.Automation.AndCondition((New-Object $PC($A::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)), (New-Object $PC($A::NameProperty, 'Install')))))
"BUTTONS named Install (banner would be the one at the top, y<150): " + (@($btn | % { [int]$_.Current.BoundingRectangle.Y }) -join ',')
$tx = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, (New-Object $PC($A::ControlTypeProperty, [System.Windows.Automation.ControlType]::Text)))
$hits = @($tx | ? { $_.Current.Name -match 'update available|0\.2\d\.\d+ update|Current version|signature|could not|failed|Download the new|error' } | % { $_.Current.Name })
"BANNER_TEXTS=" + ($hits -join ' | ')
$null = Win; Shot 'p497-final.png'
