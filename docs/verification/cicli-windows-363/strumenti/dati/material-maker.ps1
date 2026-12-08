# Material Maker: the app opens one of its example materials (copied under another name), saves it with Ctrl+S in the real window, and writes its
# settings and recent-files list to the real profile (%APPDATA%\material_maker_2). The app asks "Quit Material Maker?", so closing presses OK.
$ProofPaths = @("$D\work\prova.ptex", "$env:APPDATA\material_maker_2\mm_config.ini", "$env:APPDATA\material_maker_2\recent_files.bin")
$CleanupPaths = @("$D\work")
function MmExe { $f = Join-Path $AppDirPath 'material_maker.exe'; if (-not (Test-Path $f)) { throw 'STEP_FAILED no material_maker.exe in the app folder' }; $f }
function Close-App {
  "### close"; Procs
  $p = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue)
  $p | Where-Object { $_.MainWindowHandle -ne 0 } | ForEach-Object { $null = $_.CloseMainWindow() }
  Start-Sleep 6; Add-Type -AssemblyName System.Windows.Forms
  if (@(Get-Process -Name $Proc -ErrorAction SilentlyContinue).Count) { [System.Windows.Forms.SendKeys]::SendWait('{ENTER}') }
  for ($i = 0; $i -lt 15 -and @(Get-Process -Name $Proc -ErrorAction SilentlyContinue).Count; $i++) { Start-Sleep 1 }
  $left = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue); if ($left.Count) { $left | Stop-Process -Force }
  "CLOSED $($p.Count) forced=$($left.Count)"
  Start-Sleep 3
}
function MakeData {
  $wk = "$D\work"; New-Item -ItemType Directory -Force $wk | Out-Null
  Copy-Item "$AppDirPath\examples\lava.ptex" "$wk\prova.ptex"
  "PTEX_COPIED_SHA256=$((Get-FileHash "$wk\prova.ptex").Hash.ToLower())"
}
function UseData { "MATERIAL_OPENED_BY_OpenData" }
function OpenData {
  param([string]$shot)
  $wk = "$D\work"
  Start-Process -FilePath (MmExe) -ArgumentList @("`"$wk\prova.ptex`"") | Out-Null
  Start-Sleep 75; Procs; Win
  if ($shot -like '*old*') {
    Add-Type -AssemblyName System.Windows.Forms
    [System.Windows.Forms.SendKeys]::SendWait('^s'); Start-Sleep 6
    "PTEX_SAVED_BY_APP_SHA256=$((Get-FileHash "$wk\prova.ptex").Hash.ToLower()) bytes=$((Get-Item "$wk\prova.ptex").Length)"
  }
  Shot $shot
  Close-App
}
