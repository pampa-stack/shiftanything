#!/usr/bin/env python3
"""Writes the three jobs (a: download, identify, install; b: remove; c: look for what is left) of one proof of the generic install.
Usage: make-jobs.py <config.json> <out-dir>. The config names the package (id, name, kind, url, file, tag, sha256, size) and the verifier build.
The jobs run in VM A as the standard user W7Std and call C:\\sq\\w7\\verify<N>.exe (the example `verify_windows_standard`)."""
import json, pathlib, re, sys, urllib.parse
cfg = json.load(open(sys.argv[1])); out = pathlib.Path(sys.argv[2]); out.mkdir(parents=True, exist_ok=True)
built = pathlib.Path(__file__).resolve().parent.parent / f"built-from-{cfg['build']}.txt"
if not built.is_file():
    sys.exit(f"no {built.name}: build verifier build {cfg['build']} with build.sh first")
line = built.read_text().strip()
if not re.fullmatch(r"commit=[0-9a-f]{40} launcher-binary-sha256=[0-9a-f]{64}", line):
    sys.exit(f"{built.name} is not a BUILT-FROM record: {line!r}")
a, name = cfg['id'], cfg['name']
for key, pattern in (('id', r'[a-z0-9-]+'), ('tag', r'[A-Za-z0-9._%+@-]+'), ('asset', r'[A-Za-z0-9._%+-]{1,200}'), ('sha256', r'[0-9a-f]{64}'), ('size', r'[0-9]+'), ('repo', r'[A-Za-z0-9._-]+/[A-Za-z0-9._-]+')):
    if not re.fullmatch(pattern, str(cfg[key])):
        sys.exit(f"bad {key}: {cfg[key]!r}")
if "'" in name:
    sys.exit("bad name")
entry = {k: cfg[k] for k in ('date', 'tag', 'asset', 'kind', 'sha256', 'size', 'source', 'sample')}
url = f"https://github.com/{cfg['repo']}/releases/download/{urllib.parse.quote(cfg['tag'], safe='')}/{urllib.parse.quote(cfg['asset'])}"
release = {'tag_name': cfg['tag'], 'prerelease': False, 'assets': [{'name': cfg['asset'], 'browser_download_url': url, 'size': cfg['size'], 'digest': 'sha256:' + cfg['sha256']}]}
(out / f"{a}-entry.json").write_text(json.dumps(entry) + "\n")
(out / f"{a}-release.json").write_text(json.dumps(release) + "\n")
head = f"""$ErrorActionPreference='Stop'
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\\sq\\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\\sq\\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) {{ throw 'NOT_VM_A: this script only runs in the disposable VM A' }}
$App='{a}'; $Proc='none'; $Exes=@(); $Names=@('{name}'); $Prefix=$null; $Extra=@(); $Like='{a}'; $ForceClose=$false; $Also=@()
$Exe='C:\\sq\\w7\\verify{cfg['build']}.exe'; $ExpectBuilt='{line}'
if ((Get-FileHash 'C:\\sq\\w7\\w7common.ps1' -Algorithm SHA256).Hash.ToLower() -ne 'c1f4824fd9e652e01bc7801f614a348ea32e90c74e0d0ceaeb82b9d5e1da9611') {{ throw 'COMMON_SHA_MISMATCH' }}
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\\sq\\w7\\w7common.ps1')))
Built-From
function G {{
  param([string]$argline)
  $id = [guid]::NewGuid().ToString('N').Substring(0, 8); $o = "$W\\out\\g-$id.out"; $e = "$W\\out\\g-$id.err"
  New-Item -ItemType Directory -Force "$W\\out" | Out-Null
  $set = 'set SHIFT_WINDOWS_MSI_QA=disposable-vm& set SHIFT_WINDOWS_MSI_JOB_SECS=900& set SHIFT_STANDARD_ENTRY=' + "$W\\pkg\\{a}-entry.json" + '& set SHIFT_STANDARD_RELEASE=' + "$W\\pkg\\{a}-release.json" + '& '
  $code = Std-Run ($set + '"' + $Exe + '" ' + $argline + ' > "' + $o + '" 2> "' + $e + '"') 1200
  $text = @(Get-Content $o, $e -ErrorAction SilentlyContinue); $text; "EXIT=$code"
  $global:LastText = ($text -join "`\n"); $global:LastCode = $code
}}
$Folder = "$StdLocal\\ShiftAnything\\apps\\{a}"
function Mine {{ @(Std-Uninstall-Keys | Where-Object {{ $Names -contains $_.DisplayName }}) }}
"""
a_job = head + f"""Std-Check
Snap before
New-Item -ItemType Directory -Force "$W\\pkg" | Out-Null
foreach ($f in '{a}-entry.json', '{a}-release.json') {{ Invoke-WebRequest "http://10.0.2.2:8765/f/w7-$f" -OutFile "$W\\pkg\\$f" -UseBasicParsing }}
icacls "$W\\pkg" /grant "${{StdUser}}:(OI)(CI)R" /T /Q | Out-Null
"### detect"; G '{a} detect'
"### install"; G '{a} install'
"OUTCOME install " + $(if ($global:LastCode -eq 0 -and $global:LastText -match 'PASS install') {{ 'INSTALLED' }} else {{ 'REFUSED' }})
"FOLDER_EXISTS=$(Test-Path $Folder)"
"HKCU_ENTRIES=$((Mine | ForEach-Object {{ $_.Key + ' / ' + $_.DisplayName }}) -join '; ')"
Get-ChildItem $Folder -ErrorAction SilentlyContinue | Select-Object -First 12 | ForEach-Object {{ 'IN_FOLDER ' + $_.Name }}
"RECORD_FILE=$(Test-Path "$StdLocal\\ShiftAnything\\windows-generic.json")"
Snap after-install; Scope before after-install
"""
b_job = head + f"""$gen = "$StdLocal\\ShiftAnything\\windows-generic.json"
"### detect"; G '{a} detect'
if ($global:LastText -match 'BEFORE version') {{ "### uninstall"; G '{a} uninstall'; "OUTCOME uninstall " + $(if ($global:LastCode -eq 0 -and $global:LastText -match 'PASS uninstall') {{ 'REMOVED' }} else {{ 'FAILED' }}) }} else {{ "OUTCOME uninstall NOTHING_TO_REMOVE" }}
"""
c_job = head + f"""Snap after-remove; Scope before after-remove
"FOLDER_LEFT=$(Test-Path $Folder)"
"HKCU_ENTRIES_LEFT=$(@(Mine).Count)"
"GENERIC_RECORD_LEFT=$(if (Test-Path "$StdLocal\\ShiftAnything\\windows-generic.json") {{ (Get-Content "$StdLocal\\ShiftAnything\\windows-generic.json" -Raw).Contains('"{a}"') }} else {{ $false }})"
"PROCESSES_LEFT=$(@(Get-Process -ErrorAction SilentlyContinue | Where-Object {{ $_.Path -and $_.Path.StartsWith($Folder, [StringComparison]::OrdinalIgnoreCase) }}).Count)"
"""
for step, text in (('a', a_job), ('b', b_job), ('c', c_job)):
    (out / f"{a}-{step}.ps1").write_text(text)
