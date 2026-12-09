# Helpers UI Automation (nessun clic del mouse): trova e attiva bottoni nella finestra del launcher.
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$A = [System.Windows.Automation.AutomationElement]; $PC = [System.Windows.Automation.PropertyCondition]; $TS = [System.Windows.Automation.TreeScope]
function Uia-Root { param($proc) $p = Get-Process $proc -ErrorAction SilentlyContinue | ? { $_.MainWindowHandle -ne 0 } | Select-Object -First 1; if (-not $p) { return $null }; $A::FromHandle($p.MainWindowHandle) }
function Uia-Buttons { param($root) $c = New-Object $PC($A::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button); $root.FindAll($TS::Descendants, $c) }
# Il bottone `name` che sta nella stessa scheda (antenato entro 8 livelli) del testo `card`.
function Uia-CardButton {
  param($root, [string]$card, [string]$name)
  $walker = [System.Windows.Automation.TreeWalker]::ControlViewWalker
  foreach ($b in (Uia-Buttons $root)) {
    if ($b.Current.Name -ne $name) { continue }
    $n = $b
    for ($i = 0; $i -lt 8 -and $n; $i++) {
      $n = $walker.GetParent($n)
      if (-not $n) { break }
      $all = $n.FindAll($TS::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
      $hit = $false; foreach ($e in $all) { if ($e.Current.Name -eq $card) { $hit = $true; break } }
      if ($hit) { $cnt = @($n.FindAll($TS::Descendants, (New-Object $PC($A::NameProperty, $name)))).Count; if ($cnt -le 2) { return $b } else { break } }
    }
  }
  return $null
}
function Uia-Invoke { param($b) $b.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke() }
# Il primo bottone `name` che segue nell'albero il testo `title` (la scheda dell'app): l'albero è in ordine di documento.
function Uia-After {
  param($root, [string]$title, [string]$name)
  $all = $root.FindAll($TS::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
  $seen = $false
  foreach ($e in $all) {
    $c = $e.Current
    if (-not $seen) { if ($c.Name -eq $title -and $c.ControlType.ProgrammaticName -match 'Text|Header') { $seen = $true }; continue }
    if ($c.ControlType.ProgrammaticName -eq 'ControlType.Button') {
      if ($c.Name -eq $name) { return $e }
      if ($c.Name -ieq 'View app') { return $null }   # fine della scheda: nessun bottone `name` in questa
    }
  }
  return $null
}
function Uia-WaitButton { param([string]$proc, [string]$name, [int]$secs = 60) for ($i = 0; $i -lt $secs; $i++) { $r = Uia-Root $proc; if ($r) { $b = $r.FindFirst($TS::Descendants, (New-Object System.Windows.Automation.AndCondition((New-Object $PC($A::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)), (New-Object $PC($A::NameProperty, $name))))); if ($b) { return $b } }; Start-Sleep 1 }; return $null }
