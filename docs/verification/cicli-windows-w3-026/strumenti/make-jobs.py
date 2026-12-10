#!/usr/bin/env python3
"""Writes the three jobs (a: install old + open, b: update + open, c: remove) of one Windows C cycle and the release JSON files.
Usage: make-jobs.py <config.json> <out-dir>. The config names the app, its repo, the two tags, the packages (name, size, digest),
the process name, the folders to look at for the app's own data (`like`) and how to find its uninstall entry.
The jobs run in VM A, call the verifier build C:\\sq\\w3\\verify<N>.exe and keep the app's own data files' SHA-256 in C:\\sq\\w3\\data-<id>."""
import json, re, sys, urllib.parse, pathlib
cfg = json.load(open(sys.argv[1])); out = pathlib.Path(sys.argv[2]); out.mkdir(parents=True, exist_ok=True)
# Where the verifier comes from (#430): the lot's built-from-<build>.txt, written by build.sh from what the build job reported. Without it no job is made.
built = pathlib.Path(__file__).resolve().parent.parent / f"built-from-{cfg['build']}.txt"
if not built.is_file():
    sys.exit(f"no {built.name}: build verifier build {cfg['build']} with build.sh first, so the logs can say where it comes from")
built_line = built.read_text().strip()
if not re.fullmatch(r"commit=[0-9a-f]{40} launcher-binary-sha256=[0-9a-f]{64}", built_line):
    sys.exit(f"{built.name} is not a BUILT-FROM record: {built_line!r}")
a = cfg['id']; old, new = cfg['old'], cfg['new']
for r in (old, new):
    url = f"https://github.com/{cfg['repo']}/releases/download/{urllib.parse.quote(r['tag'], safe='')}/{urllib.parse.quote(r['name'])}"
    (out / f"{a}-{urllib.parse.quote(r['tag'], safe='')}.json").write_text(json.dumps({'tag_name': r['tag'], 'prerelease': False, 'assets': [{'name': r['name'], 'browser_download_url': url, 'size': r['size'], 'digest': 'sha256:' + r['sha256']}]}) + '\n')
exes = ','.join("'" + e + "'" for e in cfg.get('exes', []))
names = ','.join("'" + n + "'" for n in cfg['names'])
head = f"""$ErrorActionPreference='Stop'
$App='{a}'; $Proc='{cfg['proc']}'; $Exes=@({exes}); $Names=@({names}); $Prefix=$null; $Extra=@({','.join(repr(x) for x in cfg.get('extra', []))}); $Like='{cfg['like']}'; $ForceClose=${str(bool(cfg.get('force_close', False))).lower()}; $Also=@({','.join(repr(x) for x in cfg.get('also', []))})
$Exe='C:\\sq\\w3\\verify{cfg['build']}.exe'; $ExpectBuilt='{built_line}'
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\\sq\\w3\\w3common.ps1')))
Built-From
$D="$W\\data-{a}"; New-Item -ItemType Directory -Force $D | Out-Null
"""
launch = f"""V launch
Start-Sleep {cfg.get('wait', 20)}
{cfg.get('after_launch', '')}
Procs
Win
"""
(out / f'{a}-a.ps1').write_text(head + f"""if (Test-Path "$D\\since.txt") {{ throw 'cycle data already exists' }}
$since = Get-Date; $since.ToString('o') | Set-Content "$D\\since.txt"
$rel = Get-ChildItem C:\\sq\\w3\\releases -Filter '{a}-*.json'; "RELEASE_FILES=$($rel.Count)"
V detect
Std-Check
Snap before-install
V install, '{old['tag']}'
Snap after-install; Scope before-install after-install
"INSTALL_FOLDER=$StdLocal\\ShiftAnything\\apps\\{a}"; Get-ChildItem "$StdLocal\\ShiftAnything\\apps\\{a}" -File -Force | Select-Object Name, Length | Format-Table -Auto | Out-String
""" + launch + f"""Shot '{a}-open-old.png'
Close-App
$f = AppFiles $since $Like $Also; Set-Content -Path "$D\\files-1.txt" -Value (@($f) -join "`n"); "APP_DATA_FILES_1=$(@($f).Count)"; $f
""")
(out / f'{a}-b.ps1').write_text(head + f"""$since=[datetime]::Parse((Get-Content "$D\\since.txt"))
$own=@(Get-Process -Name $Proc -ErrorAction SilentlyContinue); if($own.Count){{ $own | Stop-Process -Force; Start-Sleep 3 }}
V update, '{new['tag']}'
Snap after-update; Scope before-install after-update
$f = AppFiles $since $Like $Also; Set-Content -Path "$D\\files-2.txt" -Value (@($f) -join "`n")
"DATA_AFTER_UPDATE_SAME=$(@(Compare-Object (Get-Content "$D\\files-1.txt") (Get-Content "$D\\files-2.txt")).Count -eq 0)"
""" + (launch.replace("Win\n", "Win\nClickIn " + cfg['keys_new'] + "\nAdd-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('{ESC}'); Start-Sleep 4\nWin\n") if cfg.get('keys_new') else launch) + f"""Shot '{a}-open-new.png'
Close-App
$f = AppFiles $since $Like $Also; Set-Content -Path "$D\\files-3.txt" -Value (@($f) -join "`n")
"DATA_AFTER_REOPEN_SAME=$(@(Compare-Object (Get-Content "$D\\files-2.txt") (Get-Content "$D\\files-3.txt")).Count -eq 0)"
""")
(out / f'{a}-c.ps1').write_text(head + f"""$since=[datetime]::Parse((Get-Content "$D\\since.txt"))
$p=@(Get-Process -Name $Proc -ErrorAction SilentlyContinue); if($p.Count){{ $p | Stop-Process -Force; Start-Sleep 3 }}
V uninstall
V detect
Check
Snap after-remove; Scope before-install after-remove
"INSTALL_FOLDER_LEFT=$(Test-Path "$StdLocal\\ShiftAnything\\apps\\{a}")"
$f = AppFiles $since $Like $Also; Set-Content -Path "$D\\files-4.txt" -Value (@($f) -join "`n")
"DATA_AFTER_REMOVE_SAME=$(@(Compare-Object (Get-Content "$D\\files-3.txt") (Get-Content "$D\\files-4.txt")).Count -eq 0)"
"PROCESSES_LEFT=$(@(Get-Process -Name $Proc -ErrorAction SilentlyContinue).Count)"
""")

# r: removes what an earlier try of this same cycle left (the app's own data and the folders named in `leftovers`), by exact path.
left = [f"C:\\sq\\w3\\data-{a}"] + cfg.get('leftovers', [])
(out / f'{a}-r.ps1').write_text("$ProgressPreference='SilentlyContinue'\n" + ''.join(f"if (Test-Path -LiteralPath '{p}') {{ Remove-Item -LiteralPath '{p}' -Recurse -Force; 'REMOVED {p}' }}\n" for p in left) + "Invoke-WebRequest http://10.0.2.2:8765/f/w3common.ps1 -OutFile C:\\sq\\w3\\w3common.ps1 -UseBasicParsing\n")
