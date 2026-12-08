# Material Maker: the app exports one of its example materials from the command line; its settings go to the real profile.
$ProofPaths = @("$D\work\out")
$CleanupPaths = @("$D\work")
function MmExe { $f = Join-Path $AppDirPath 'material_maker.exe'; if (-not (Test-Path $f)) { throw 'STEP_FAILED no material_maker.exe in the app folder' }; $f }
function MakeData {
  $m = MmExe; $w = "$D\work"; New-Item -ItemType Directory -Force "$w\out" | Out-Null
  Copy-Item "$AppDirPath\examples\lava.ptex" "$w\lava.ptex"
  try { Run $m @('--help') 60 } catch { "HELP_FAILED $_" }
  Run $m @('--export-material', '--target', 'Godot', '-o', "`"$w\out\lava`"", "`"$w\lava.ptex`"") 240
  "OUT_FILES=$(@(Get-ChildItem "$w\out" -Recurse -File).Count)"
}
function UseData {
  $m = MmExe; $w = "$D\work"; New-Item -ItemType Directory -Force "$w\out-new" | Out-Null
  Run $m @('--export-material', '--target', 'Godot', '-o', "`"$w\out-new\lava`"", "`"$w\lava.ptex`"") 240
  "OUT_NEW_FILES=$(@(Get-ChildItem "$w\out-new" -Recurse -File).Count)"
}
