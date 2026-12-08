#!/usr/bin/env python3
"""Writes the probe job of one setup program: make-probe.py <id> <family inno|nsis> <url> <sha256> <name> > job.ps1
The probe runs in VM A, as the standard user, the same silent install and uninstall the launcher will run (same switches, __COMPAT_LAYER=RunAsInvoker,
a folder under the user's own profile), and reports where the program and its uninstaller are, whether anything was written for the whole machine
(HKLM, Program Files, ProgramData, services) and what the user's own uninstall entries say. It only finds out what the table needs; the cycle itself goes
through the launcher's engine."""
import sys
app, family, url, sha, name = sys.argv[1:6]
if family == 'inno':
    install = '$f (\'/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /CURRENTUSER /DIR="\' + $dir + \'"\')'
    uninstall = '(\'/VERYSILENT /SUPPRESSMSGBOXES /NORESTART\')'
else:
    install = '$f (\'/S /D=\' + $dir)'
    uninstall = '(\'/S _?=\' + $dir)'
print(f'''$ProgressPreference='SilentlyContinue'; $ErrorActionPreference='Continue'
$W='C:\\sq\\w3'; $Exe='C:\\sq\\w3\\none.exe'; $ExpectBuilt='probe'
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\\sq\\w3\\w3common.ps1')))
$null = Std-Ensure
function Probe-Line {{ param($exe, $argline) 'set __COMPAT_LAYER=RunAsInvoker& "' + $exe + '" ' + $argline }}
$id='{app}'; $name='{name}'; $dir="$StdLocal\\ShiftAnything\\apps\\$id-probe"
New-Item -ItemType Directory -Force "$W\\pkg" | Out-Null
$f="$W\\pkg\\$name"
if(-not (Test-Path $f)){{ Invoke-WebRequest '{url}' -OutFile $f -UseBasicParsing }}
$h=(Get-FileHash $f -Algorithm SHA256).Hash.ToLower(); "DOWNLOAD $name bytes=$((Get-Item $f).Length) sha256=$h expected={sha} match=$($h -eq '{sha}')"
if($h -ne '{sha}'){{ throw 'DIGEST_MISMATCH' }}
icacls $f /grant "${{StdUser}}:R" | Out-Null
Std-Check
Snap before
$code = Std-Run (Probe-Line {install}) 900
"INSTALL_EXIT=$code"
Start-Sleep 5
"### folder"; Get-ChildItem $dir -Force -ErrorAction SilentlyContinue | Select-Object Name,Length | Format-Table -Auto | Out-String -Width 200
"### exes"; Get-ChildItem $dir -Filter *.exe -Force -ErrorAction SilentlyContinue | ForEach-Object {{ "{{0}} {{1}} {{2}}" -f $_.Name, $_.VersionInfo.ProductVersion, $_.VersionInfo.FileDescription }}
"### user uninstall entries"; Std-Uninstall-Keys | ForEach-Object {{ "{{0}} = {{1}}" -f $_.Key, $_.DisplayName }}
Snap after-install
Scope before after-install
Get-Process | Where-Object {{ $_.Path -and $_.Path.StartsWith($dir) }} | ForEach-Object {{ "RUNNING_AFTER_INSTALL $($_.Name)" ; $_ | Stop-Process -Force }}
$u=@(Get-ChildItem $dir -File -Force -ErrorAction SilentlyContinue | Where-Object {{ $_.Name -match '^(unins|uninst|uninstall)' -and $_.Extension -eq '.exe' }})
"UNINSTALLERS=$($u.Name -join ',')"
if($u.Count){{ $code = Std-Run (Probe-Line $u[0].FullName {uninstall}) 900; "UNINSTALL_EXIT=$code"; Start-Sleep 12 }}
"### folder after uninstall"; Get-ChildItem $dir -Force -Recurse -ErrorAction SilentlyContinue | Select-Object FullName,Length | Format-Table -Auto | Out-String -Width 200
Snap after-uninstall
Scope before after-uninstall
Remove-Item -LiteralPath $dir -Recurse -Force -ErrorAction SilentlyContinue
''')
