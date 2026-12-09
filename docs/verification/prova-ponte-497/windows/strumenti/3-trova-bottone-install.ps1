# runner-timeout-secs: 300
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$A = [System.Windows.Automation.AutomationElement]; $PC = [System.Windows.Automation.PropertyCondition]
$p = Get-Process ShiftAnything -ErrorAction Stop | Select-Object -First 1
$root = $A::FromHandle($p.MainWindowHandle)
$cond = New-Object System.Windows.Automation.AndCondition((New-Object $PC($A::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)), (New-Object $PC($A::NameProperty, 'Install')))
$found = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, $cond)
"BUTTONS named Install: $($found.Count)"
foreach ($e in $found) { $r = $e.Current.BoundingRectangle; "  rect x=$([int]$r.X) y=$([int]$r.Y) w=$([int]$r.Width) h=$([int]$r.Height) offscreen=$($e.Current.IsOffscreen)" }
$t = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, (New-Object $PC($A::ControlTypeProperty, [System.Windows.Automation.ControlType]::Text)))
foreach ($e in $t) { $n = $e.Current.Name; if ($n -match 'update|Current version') { $r = $e.Current.BoundingRectangle; "TEXT [$n] y=$([int]$r.Y)" } }
