# Cutter: the rizin engine shipped inside Cutter analyses a program and saves a project file; Cutter's own settings file is in the real profile.
$ProofPaths = @("$D\work\prova.rzdb")
$CleanupPaths = @("$D\work")
function RizinExe { $f = Get-ChildItem -LiteralPath $AppDirPath -File -Filter rizin.exe | Select-Object -First 1; if (-not $f) { throw 'STEP_FAILED no rizin.exe in the app folder' }; $f.FullName }
function MakeData {
  $r = RizinExe; "RIZIN_EXE=$r"; $w = "$D\work"; New-Item -ItemType Directory -Force $w | Out-Null
  Copy-Item "$env:SystemRoot\System32\find.exe" "$w\campione.exe"
  Run $r @('-q', '-c', "`"aa; afl~?; Ps $w\prova.rzdb`"", "$w\campione.exe") 300
  if (-not (Test-Path "$w\prova.rzdb")) { throw 'STEP_FAILED no project file was saved' }
}
function UseData {
  $r = RizinExe; $w = "$D\work"
  Run $r @('-q', '-p', "$w\prova.rzdb", '-c', '"afl~?"') 300
}
