# Cutter: the rizin engine shipped inside Cutter analyses a program and saves a project file; the new version's rizin must read it back and list the same functions.
# Cutter's own settings file (%APPDATA%\rizin\cutter.ini, written when the window closes) is in the proof set too.
$ProofPaths = @("$D\work\prova.rzdb", "$env:APPDATA\rizin\cutter.ini")
$CleanupPaths = @("$D\work")
function RizinExe { $f = Get-ChildItem -LiteralPath $AppDirPath -File -Filter rizin.exe | Select-Object -First 1; if (-not $f) { throw 'STEP_FAILED no rizin.exe in the app folder' }; $f.FullName }
# The function list rizin printed (lines that start with an address), from the last Run.
function Funcs { @(($global:RunOut -split "`n") | Where-Object { $_ -match '^0x' }) }
function MakeData {
  $r = RizinExe; "RIZIN_EXE=$r"; $wk = "$D\work"; New-Item -ItemType Directory -Force $wk | Out-Null
  Copy-Item "$env:SystemRoot\System32\find.exe" "$wk\campione.exe"
  Run $r @('-q', '-c', "`"aa; afl; Ps $wk\prova.rzdb`"", "$wk\campione.exe") 300
  if (-not (Test-Path "$wk\prova.rzdb")) { throw 'STEP_FAILED no project file was saved' }
  Lines "$D\afl-1.txt" @(Funcs)
}
function UseData {
  $r = RizinExe; $wk = "$D\work"
  Run $r @('-q', '-p', "$wk\prova.rzdb", '-c', '"afl"') 300
  $now = @(Funcs); $same = ((Get-Content "$D\afl-1.txt") -join "`n") -eq ($now -join "`n")
  "FUNCTIONS_LISTED_BY_NEW_RIZIN=$($now.Count) SAME_AS_BEFORE=$same"
  if (-not $same -or -not $now.Count) { throw 'STEP_FAILED the new rizin did not list the functions saved in the project' }
}
