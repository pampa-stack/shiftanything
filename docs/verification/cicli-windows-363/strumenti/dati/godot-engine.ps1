# Godot: the editor itself saves a scene in a project folder (script run by the editor, headless), imports the project, and writes its settings to the real profile.
$GodotName = 'Godot_v*_win64.exe'
$ProofPaths = @("$D\work\proj\main.tscn", "$D\work\proj\.godot\global_script_class_cache.cfg", "$D\work\proj\.godot\scene_groups_cache.cfg", "$env:APPDATA\Godot\projects.cfg", "$env:APPDATA\Godot\editor_settings-4.7.tres")
$CleanupPaths = @("$D\work")
function GodotExe { $f = Get-ChildItem -LiteralPath $AppDirPath -File -Filter $GodotName | Where-Object { $_.Name -notlike '*console*' } | Select-Object -First 1; if (-not $f) { throw 'STEP_FAILED no Godot editor in the app folder' }; $f.FullName }
function MakeData {
  $g = GodotExe; "GODOT_EXE=$g"
  $p = "$D\work\proj"; New-Item -ItemType Directory -Force $p | Out-Null
  Set-Content "$p\project.godot" "config_version=5`n`n[application]`n`nconfig/name=`"Prova 363`"`n"
  Set-Content "$p\make.gd" "extends SceneTree`nfunc _init():`n`tvar root = Node2D.new()`n`troot.name = `"Radice`"`n`tvar child = Sprite2D.new()`n`tchild.name = `"Figlio`"`n`troot.add_child(child)`n`tchild.owner = root`n`tvar scene = PackedScene.new()`n`tscene.pack(root)`n`tprint(`"SAVE_ERR=`", ResourceSaver.save(scene, `"res://main.tscn`"))`n`tquit()`n"
  Set-Content "$p\check.gd" "extends SceneTree`nfunc _init():`n`tvar node = (load(`"res://main.tscn`") as PackedScene).instantiate()`n`tprint(`"ROOT=`", node.name, `" CHILD=`", node.get_child(0).name)`n`tquit()`n"
  Run $g @('--headless', '--path', "`"$p`"", '--script', 'res://make.gd')
  Run $g @('--headless', '--path', "`"$p`"", '--import')
  if (-not (Test-Path "$p\main.tscn")) { throw 'STEP_FAILED the editor did not save main.tscn' }
}
function UseData {
  $g = GodotExe; $p = "$D\work\proj"
  Run $g @('--headless', '--path', "`"$p`"", '--script', 'res://check.gd')
}
function OpenData {
  param([string]$shot)
  $g = GodotExe; $p = "$D\work\proj"
  Start-Process -FilePath $g -ArgumentList @('--editor', '--path', "`"$p`"") | Out-Null
  Start-Sleep 45; Procs; Win
  if ($script:Rect) { Shot $shot }
  Close-App
}
