# Kopia: the app's own command-line tool (inside KopiaUI) makes a real repository and a snapshot; its settings go to the real profile.
$ProofPaths = @("$env:APPDATA\kopia\repository.config", "$D\work\repo")
$CleanupPaths = @("$D\work", "$D\fresh", "$D\pw.txt")
function KopiaCli { $f = Get-ChildItem -LiteralPath $AppDirPath -Recurse -Filter kopia.exe -File | Select-Object -First 1; if (-not $f) { throw 'STEP_FAILED no kopia.exe in the app folder' }; $f.FullName }
function MakeData {
  $k = KopiaCli; "KOPIA_CLI=$k"
  $wk = "$D\work"; New-Item -ItemType Directory -Force "$wk\src", "$wk\restore" | Out-Null
  [guid]::NewGuid().ToString('N') | Set-Content "$D\pw.txt"; $env:KOPIA_PASSWORD = (Get-Content "$D\pw.txt")
  'dati veri di prova #363' | Set-Content "$wk\src\nota.txt"
  Run $k @('repository', 'create', 'filesystem', '--path', "$wk\repo")
  Run $k @('snapshot', 'create', "$wk\src")
  Run $k @('snapshot', 'list')
}
function UseData {
  $k = KopiaCli; $wk = "$D\work"; $env:KOPIA_PASSWORD = (Get-Content "$D\pw.txt")
  Run $k @('repository', 'status')
  Run $k @('snapshot', 'list', "$wk\src")
  $j = & $k snapshot list "$wk\src" --json 2>$null | ConvertFrom-Json
  $id = @($j)[-1].id; "SNAPSHOT_ID=$id"
  Run $k @('restore', $id, "$wk\restore")
  $a = (Get-FileHash "$wk\src\nota.txt").Hash; $b = (Get-FileHash "$wk\restore\nota.txt").Hash
  "RESTORED_SAME_AS_SOURCE=$($a -eq $b)"
}
# With a repository connected KopiaUI stays in the tray and opens no window. After the update, to still see the new version's own window, the
# installed program is started once more with an empty profile (APPDATA and LOCALAPPDATA point to new folders for that start only): it shows its start screen.
function OpenData {
  param([string]$shot)
  if ($shot -notlike '*new*') { return }
  $k = Join-Path $AppDirPath 'KopiaUI.exe'; $a = $env:APPDATA; $l = $env:LOCALAPPDATA
  New-Item -ItemType Directory -Force "$D\fresh\Roaming", "$D\fresh\Local" | Out-Null
  $env:APPDATA = "$D\fresh\Roaming"; $env:LOCALAPPDATA = "$D\fresh\Local"
  try { V launch } finally { $env:APPDATA = $a; $env:LOCALAPPDATA = $l }
  Start-Sleep 60; Procs; Win
  if ($script:Rect) { Shot 'kopia-open-new-empty-profile.png' }
  Close-App
}
# KopiaUI starts its own `kopia.exe server` child; when the UI is stopped that child can stay behind and a later start then finds the server taken.
# So a close also stops the `kopia` processes that run from the app's own folder, and the process list shows them.
function KopiaChildren { @(Get-Process -Name kopia -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$env:LOCALAPPDATA\ShiftAnything\apps\kopia\*" }) }
function Close-App {
  "### close"; Procs; "KOPIA_SERVER_PROCESSES=$(@(KopiaChildren).Count)"
  $p = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue)
  $p | Where-Object { $_.MainWindowHandle -ne 0 } | ForEach-Object { $null = $_.CloseMainWindow() }
  for ($i = 0; $i -lt 10 -and @(Get-Process -Name $Proc -ErrorAction SilentlyContinue).Count; $i++) { Start-Sleep 1 }
  $left = @(Get-Process -Name $Proc -ErrorAction SilentlyContinue); if ($left.Count) { $left | Stop-Process -Force }
  $kids = @(KopiaChildren); if ($kids.Count) { $kids | Stop-Process -Force }
  "CLOSED $($p.Count) forced=$($left.Count) kopia_server_stopped=$($kids.Count)"
  Start-Sleep 3
}
