#!/usr/bin/env python3
"""Writes the probe job of one setup program: make-probe.py <id> <family inno|nsis> <url> <sha256> <name> > job.ps1
The probe runs in VM A the same silent install and uninstall the launcher will run (same switches, __COMPAT_LAYER=RunAsInvoker,
a folder under the user's own profile), and reports where the program and its uninstaller are and whether anything was written
for the whole machine (HKLM, Program Files, ProgramData, services). It only finds out what the table needs; the cycle itself
goes through the launcher's engine."""
import sys
app, family, url, sha, name = sys.argv[1:6]
if family == 'inno':
    install = "'/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /CURRENTUSER /DIR=\"' + $dir + '\"'"
    uninstall = "'/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'"
else:
    install = "'/S /D=' + $dir"
    uninstall = "'/S _?=' + $dir"
print(f'''$ProgressPreference='SilentlyContinue'; $ErrorActionPreference='Continue'
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\\sq\\w2\\w2common.ps1')))
$id='{app}'; $name='{name}'; $dir="$env:LOCALAPPDATA\\ShiftAnything\\apps\\$id-probe"
New-Item -ItemType Directory -Force "$W\\pkg" | Out-Null
$f="$W\\pkg\\$name"
if(-not (Test-Path $f)){{ Invoke-WebRequest '{url}' -OutFile $f -UseBasicParsing }}
$h=(Get-FileHash $f -Algorithm SHA256).Hash.ToLower(); "DOWNLOAD $name bytes=$((Get-Item $f).Length) sha256=$h expected={sha} match=$($h -eq '{sha}')"
if($h -ne '{sha}'){{ throw 'DIGEST_MISMATCH' }}
Snap before
$env:__COMPAT_LAYER='RunAsInvoker'
$p=Start-Process -FilePath $f -ArgumentList ({install}) -PassThru -Wait
"INSTALL_EXIT=$($p.ExitCode)"
Start-Sleep 5
"### folder"; Get-ChildItem $dir -Force -ErrorAction SilentlyContinue | Select-Object Name,Length | Format-Table -Auto | Out-String -Width 200
"### exes"; Get-ChildItem $dir -Filter *.exe -Force -ErrorAction SilentlyContinue | ForEach-Object {{ "{{0}} {{1}} {{2}}" -f $_.Name, $_.VersionInfo.ProductVersion, $_.VersionInfo.FileDescription }}
"### hkcu uninstall"; Get-ItemProperty 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*' -ErrorAction SilentlyContinue | Select-Object PSChildName,DisplayName,DisplayVersion,Publisher,InstallLocation,UninstallString,QuietUninstallString | Format-List | Out-String -Width 250
Snap after-install
Scope before after-install
Get-Process | Where-Object {{ $_.Path -and $_.Path.StartsWith($dir) }} | ForEach-Object {{ "RUNNING_AFTER_INSTALL $($_.Name)" ; $_ | Stop-Process -Force }}
$u=@(Get-ChildItem $dir -File -Force -ErrorAction SilentlyContinue | Where-Object {{ $_.Name -match '^(unins|uninst|uninstall)' -and $_.Extension -eq '.exe' }})
"UNINSTALLERS=$($u.Name -join ',')"
if($u.Count){{ $p=Start-Process -FilePath $u[0].FullName -ArgumentList ({uninstall}) -PassThru -Wait; "UNINSTALL_EXIT=$($p.ExitCode)"; Start-Sleep 12 }}
"### folder after uninstall"; Get-ChildItem $dir -Force -Recurse -ErrorAction SilentlyContinue | Select-Object FullName,Length | Format-Table -Auto | Out-String -Width 200
Snap after-uninstall
Scope before after-uninstall
''')
