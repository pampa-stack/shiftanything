# Kopia: the app's own command-line tool (inside KopiaUI) makes a real repository and a snapshot; its settings go to the real profile.
$ProofPaths = @("$env:APPDATA\kopia\repository.config", "$D\work\repo")
$CleanupPaths = @("$D\work", "$D\pw.txt")
function KopiaCli { $f = Get-ChildItem -LiteralPath $AppDirPath -Recurse -Filter kopia.exe -File | Select-Object -First 1; if (-not $f) { throw 'STEP_FAILED no kopia.exe in the app folder' }; $f.FullName }
function MakeData {
  $k = KopiaCli; "KOPIA_CLI=$k"
  $w = "$D\work"; New-Item -ItemType Directory -Force "$w\src", "$w\restore" | Out-Null
  [guid]::NewGuid().ToString('N') | Set-Content "$D\pw.txt"; $env:KOPIA_PASSWORD = (Get-Content "$D\pw.txt")
  'dati veri di prova #363' | Set-Content "$w\src\nota.txt"
  Run $k @('repository', 'create', 'filesystem', '--path', "$w\repo")
  Run $k @('snapshot', 'create', "$w\src")
  Run $k @('snapshot', 'list')
}
function UseData {
  $k = KopiaCli; $w = "$D\work"; $env:KOPIA_PASSWORD = (Get-Content "$D\pw.txt")
  Run $k @('repository', 'status')
  Run $k @('snapshot', 'list', "$w\src")
  $j = & $k snapshot list "$w\src" --json 2>$null | ConvertFrom-Json
  $id = @($j)[-1].id; "SNAPSHOT_ID=$id"
  Run $k @('restore', $id, "$w\restore")
  $a = (Get-FileHash "$w\src\nota.txt").Hash; $b = (Get-FileHash "$w\restore\nota.txt").Hash
  "RESTORED_SAME_AS_SOURCE=$($a -eq $b)"
}
