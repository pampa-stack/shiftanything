#!/usr/bin/env python3
"""Writes the three jobs (a: download, identify, install; b: remove; c: look for what is left) of one proof of the generic install.
Usage: make-jobs.py <config.json> <out-dir>. The config names the package (id, name, kind, url, file, tag, sha256, size) and the verifier build.
The jobs run in VM A as the standard user W5Std and call C:\\sq\\w5\\verify<N>.exe (the example `verify_windows_generic`)."""
import json, pathlib, re, sys
cfg = json.load(open(sys.argv[1])); out = pathlib.Path(sys.argv[2]); out.mkdir(parents=True, exist_ok=True)
built = pathlib.Path(__file__).resolve().parent.parent / f"built-from-{cfg['build']}.txt"
if not built.is_file():
    sys.exit(f"no {built.name}: build verifier build {cfg['build']} with build.sh first")
line = built.read_text().strip()
if not re.fullmatch(r"commit=[0-9a-f]{40} launcher-binary-sha256=[0-9a-f]{64}", line):
    sys.exit(f"{built.name} is not a BUILT-FROM record: {line!r}")
a, name, kind = cfg['id'], cfg['name'], cfg['kind']
for key, pattern in (('id', r'[a-z0-9-]+'), ('kind', r'nsis|inno|msi|zip'), ('sha256', r'[0-9a-f]{64}'), ('size', r'[0-9]+'), ('file', r'[A-Za-z0-9._%+-]+'), ('tag', r'[A-Za-z0-9._%+-]+')):
    if not re.fullmatch(pattern, str(cfg[key])):
        sys.exit(f"bad {key}: {cfg[key]!r}")
if not re.fullmatch(r"https://github\.com/[A-Za-z0-9._-]+/[A-Za-z0-9._-]+/releases/download/[A-Za-z0-9._%+-]+/[A-Za-z0-9._%+-]+", cfg['url']) or "'" in name:
    sys.exit("bad url or name")
head = f"""$ErrorActionPreference='Stop'
$App='{a}'; $Proc='none'; $Exes=@(); $Names=@('{name}'); $Prefix=$null; $Extra=@(); $Like='{a}'; $ForceClose=$false; $Also=@()
$Exe='C:\\sq\\w5\\verify{cfg['build']}.exe'; $ExpectBuilt='{line}'
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\\sq\\w5\\w5common.ps1')))
Built-From
function G {{
  param([string]$argline)
  $id = [guid]::NewGuid().ToString('N').Substring(0, 8); $o = "$W\\out\\g-$id.out"; $e = "$W\\out\\g-$id.err"
  New-Item -ItemType Directory -Force "$W\\out" | Out-Null
  $code = Std-Run ('set SHIFT_WINDOWS_MSI_QA=disposable-vm& "' + $Exe + '" ' + $argline + ' > "' + $o + '" 2> "' + $e + '"')
  $text = @(Get-Content $o, $e -ErrorAction SilentlyContinue); $text; "EXIT=$code"
  $global:LastText = ($text -join "`n"); $global:LastCode = $code
}}
$Folder = "$StdLocal\\ShiftAnything\\apps\\{a}"
function Mine {{ @(Std-Uninstall-Keys | Where-Object {{ $Names -contains $_.DisplayName }}) }}
"""
a_job = head + f"""Std-Check
Snap before
New-Item -ItemType Directory -Force "$W\\pkg" | Out-Null; $f = "$W\\pkg\\{cfg['file']}"
Invoke-WebRequest '{cfg['url']}' -OutFile $f -UseBasicParsing
$h = (Get-FileHash $f -Algorithm SHA256).Hash.ToLower(); "DOWNLOAD {cfg['file']} bytes=$((Get-Item $f).Length) sha256=$h expected={cfg['sha256']} match=$($h -eq '{cfg['sha256']}')"
if ($h -ne '{cfg['sha256']}') {{ throw 'DIGEST_MISMATCH' }}
icacls $f /grant "${{StdUser}}:R" | Out-Null
"### identify"; G ('identify "' + $f + '"')
"### install"
G ('install {a} "{name}" {kind} "' + $f + '" {cfg['tag']} {cfg['sha256']} {cfg['size']}')
"OUTCOME install " + $(if ($global:LastCode -eq 0 -and $global:LastText -match 'PASS install') {{ 'INSTALLED' }} else {{ 'REFUSED' }})
"FOLDER_EXISTS=$(Test-Path $Folder)"
"HKCU_ENTRIES=$((Mine | ForEach-Object {{ $_.Key + ' / ' + $_.DisplayName }}) -join '; ')"
Snap after-install; Scope before after-install
Get-ChildItem $Folder -ErrorAction SilentlyContinue | Select-Object -First 12 | ForEach-Object {{ 'IN_FOLDER ' + $_.Name }}
"""
b_job = head + f"""$kept = "$StdLocal\\ShiftAnything\\generic-proof-{a}.json"
"RECORD_KEPT=$(Test-Path $kept)"
if (Test-Path $kept) {{ "### remove"; G 'remove {a} "{name}"'; "OUTCOME remove " + $(if ($global:LastCode -eq 0 -and $global:LastText -match 'PASS remove') {{ 'REMOVED' }} else {{ 'FAILED' }}) }} else {{ "OUTCOME remove NOTHING_TO_REMOVE" }}
"""
c_job = head + f"""Snap after-remove; Scope before after-remove
"FOLDER_LEFT=$(Test-Path $Folder)"
"HKCU_ENTRIES_LEFT=$(@(Mine).Count)"
"PROCESSES_LEFT=$(@(Get-Process -ErrorAction SilentlyContinue | Where-Object {{ $_.Path -and $_.Path.StartsWith($Folder, [StringComparison]::OrdinalIgnoreCase) }}).Count)"
"""
for step, text in (('a', a_job), ('b', b_job), ('c', c_job)):
    (out / f"{a}-{step}.ps1").write_text(text)
