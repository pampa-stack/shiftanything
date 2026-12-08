#!/usr/bin/env python3
"""Writes the jobs of one #363 Windows A cycle: r (reset of what an earlier try left), a (old version: install, open, the app makes its
data), b (update, compare the data, open the new version, use the data), c (remove, compare again), x (delete only what this cycle made).
Usage: make-jobs.py <apps/config.json> <out-dir>. The data of each app is in dati/<id>.ps1 (it defines $ProofPaths, $CleanupPaths,
MakeData and UseData). Everything runs in VM A against the user's real profile, with the verifier built from the code of main."""
import json, sys, urllib.parse, pathlib
here = pathlib.Path(__file__).resolve().parent
cfg = json.load(open(sys.argv[1])); out = pathlib.Path(sys.argv[2]); out.mkdir(parents=True, exist_ok=True)
a = cfg['id']; old, new = cfg['old'], cfg['new']
for r in (old, new):
    url = f"https://github.com/{cfg['repo']}/releases/download/{urllib.parse.quote(r['tag'], safe='')}/{urllib.parse.quote(r['name'])}"
    (out / f"{a}-{urllib.parse.quote(r['tag'], safe='')}.json").write_text(json.dumps({'tag_name': r['tag'], 'prerelease': False, 'assets': [{'name': r['name'], 'browser_download_url': url, 'size': r['size'], 'digest': 'sha256:' + r['sha256']}]}) + '\n')
frag = (here / 'dati' / f'{a}.ps1').read_text()
exes = ','.join("'" + e + "'" for e in cfg.get('exes', []))
names = ','.join("'" + n + "'" for n in cfg['names'])
head = f"""$ErrorActionPreference='Stop'
$App='{a}'; $Proc='{cfg['proc']}'; $Exes=@({exes}); $Names=@({names}); $Prefix=$null; $Like='{cfg['like']}'; $Also=@()
$Exe='C:\\sq\\ct363\\verify{cfg['build']}.exe'
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\\sq\\ct363\\c363common.ps1')))
$D="$W\\data-{a}"; New-Item -ItemType Directory -Force $D | Out-Null
{frag}
"""
def body(text):
    return "try {\n" + text + "} catch { 'STEP_FAILED ' + ($_ | Out-String) }\n"
launch = f"""V launch
Start-Sleep {cfg.get('wait', 25)}
Procs
Win
if (-not $script:Rect) {{ "NO_WINDOW_LAUNCH_AGAIN"; V launch; Start-Sleep 10; Procs; Win }}
"""
(out / f'{a}-a.ps1').write_text(head + body(f"""if (Test-Path "$D\\since.txt") {{ throw 'cycle data already exists' }}
$since = Get-Date; $since.ToString('o') | Set-Content "$D\\since.txt"
ProfileList | Set-Content "$D\\before-files.txt"; ProfileDirs | Set-Content "$D\\before-dirs.txt"; "PROFILE_BEFORE_FILES=$(@(Get-Content "$D\\before-files.txt").Count)"
"PROFILE_BEFORE: " + ((Get-ChildItem $env:APPDATA, $env:LOCALAPPDATA -Directory -Force | ForEach-Object Name) -join ', ')
$rel = Get-ChildItem C:\\sq\\ct363\\releases -Filter '{a}-*.json'; "RELEASE_FILES=$($rel.Count)"
V detect
V install, '{old['tag']}'
""" + launch + f"""Shot '{a}-open-old.png'
Close-App
$script:AppDirPath = AppDir; "APP_DIR=$AppDirPath"
MakeData
if (Get-Command OpenData -ErrorAction SilentlyContinue) {{ OpenData '{a}-data-old.png' }}
$f = AppFiles $since $Like $Also; $f | Set-Content "$D\\files-1.txt"; "APP_PROFILE_FILES_1=$(@($f).Count)"; $f
SaveProof 1
"""))
(out / f'{a}-b.ps1').write_text(head + body(f"""$since=[datetime]::Parse((Get-Content "$D\\since.txt"))
$own=@(Get-Process -Name $Proc -ErrorAction SilentlyContinue); if($own.Count){{ $own | Stop-Process -Force; Start-Sleep 3 }}
V update, '{new['tag']}'
$script:AppDirPath = AppDir; "APP_DIR=$AppDirPath"
SaveProof 2 | Select-Object -First 1
CompareProof 1 2 PROOF_AFTER_UPDATE_SAME
$f = AppFiles $since $Like $Also; $f | Set-Content "$D\\files-2.txt"
"PROFILE_AFTER_UPDATE_SAME=$(@(Compare-Object (Get-Content "$D\\files-1.txt") (Get-Content "$D\\files-2.txt")).Count -eq 0)"
UseData
""" + launch + f"""Shot '{a}-open-new.png'
Close-App
if (Get-Command OpenData -ErrorAction SilentlyContinue) {{ OpenData '{a}-data-new.png' }}
SaveProof 3 | Select-Object -First 1
CompareProof 2 3 PROOF_AFTER_REOPEN_SAME
CompareProof 1 3 PROOF_AFTER_REOPEN_VS_FIRST
$f = AppFiles $since $Like $Also; $f | Set-Content "$D\\files-3.txt"
"""))
(out / f'{a}-c.ps1').write_text(head + body(f"""$since=[datetime]::Parse((Get-Content "$D\\since.txt"))
$p=@(Get-Process -Name $Proc -ErrorAction SilentlyContinue); if($p.Count){{ $p | Stop-Process -Force; Start-Sleep 3 }}
V uninstall
V detect
Check
SaveProof 4 | Select-Object -First 1
CompareProof 3 4 PROOF_AFTER_REMOVE_SAME
"PROCESSES_LEFT=$(@(Get-Process -Name $Proc -ErrorAction SilentlyContinue).Count)"
"""))
# x: removes exactly what this cycle made, by listed path, once its logs were read.
(out / f'{a}-x.ps1').write_text(head + body("""$before = @(Get-Content "$D\\before-files.txt"); $beforeDirs = @(Get-Content "$D\\before-dirs.txt")
$added = @(ProfileList | Where-Object { $before -notcontains $_ }); "ADDED_FILES=$($added.Count)"; $added | ForEach-Object { "  $_" }
foreach ($p in $added) { Remove-Item -LiteralPath $p -Force; "REMOVED $p" }
$newDirs = @(ProfileDirs | Where-Object { $beforeDirs -notcontains $_ } | Sort-Object Length -Descending)
foreach ($p in $newDirs) { if (@(Get-ChildItem -LiteralPath $p -Force -ErrorAction SilentlyContinue).Count -eq 0) { Remove-Item -LiteralPath $p -Force; "REMOVED_DIR $p" } else { "KEPT_DIR $p" } }
foreach ($p in $CleanupPaths) { if (Test-Path -LiteralPath $p) { Remove-Item -LiteralPath $p -Recurse -Force; "REMOVED $p" } else { "ABSENT $p" } }
Remove-Item -LiteralPath $D -Recurse -Force; "REMOVED $D"
"""))
# r: remove nothing of the profile; only resets the guest's record of an earlier try of this cycle and refreshes the shared script.
(out / f'{a}-r.ps1').write_text("""$ProgressPreference='SilentlyContinue'
New-Item -ItemType Directory -Force C:\\sq\\ct363\\releases | Out-Null
Invoke-WebRequest http://10.0.2.2:8765/f/c363common.ps1 -OutFile C:\\sq\\ct363\\c363common.ps1 -UseBasicParsing
"R_DONE"
""")
