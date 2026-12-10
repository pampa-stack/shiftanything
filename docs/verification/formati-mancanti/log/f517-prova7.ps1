# Prova7 dal vivo della #517 (branch f/formati-mancanti), dopo la revisione Copilot 2
# (Source=ALLUSERS per il tipo 51, numeri MSI a 2 byte, niente clone per cella),
# come utente standard W7Std: identify di due per utente e due per macchina,
# vikunja rifiutato dopo aver girato, normcap e sniffnet rifiutati prima di
# girare, zulip solo identificato (regola dei due tentativi: nessun install).
# due MSI per utente si installano e si rimuovono come utente standard W7Std,
# un MSI per macchina viene rifiutato con frase prima di girare.
# Gira elevato come ogni lavoro VM-A; il verificatore gira come W7Std.
$ErrorActionPreference='Stop'
# Guard: this script only runs in the disposable VM A, before anything is touched.
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\sq\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\sq\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A: this script only runs in the disposable VM A' }
'GUARD_OK vm-a ' + $env:COMPUTERNAME
$W = 'C:\sq\w7'
$Exe = "$W\f517-generic.exe"
$ExpectBuilt = 'f517 ab465485 launcher-binary-sha256=4f4ec40a93acbb3621a6e6122f0e1b3917716b0b73b05d0f8ed1856cd7ae773c'
if ((Get-FileHash 'C:\sq\w7\w7common.ps1' -Algorithm SHA256).Hash.ToLower() -ne 'c1f4824fd9e652e01bc7801f614a348ea32e90c74e0d0ceaeb82b9d5e1da9611') { throw 'COMMON_SHA_MISMATCH' }
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\w7\w7common.ps1')))
$Files = @(
  @('f517-generic.exe', '4f4ec40a93acbb3621a6e6122f0e1b3917716b0b73b05d0f8ed1856cd7ae773c'),
  @('Vikunja.Desktop-v2.8.0.msi', '799544a17624f130eb8892405ad4dbd7c49fe60a01826367a867e3798c968ca6'),
  @('NormCap-0.6.0-x86_64-Windows.msi', '3dc7eed6ab1834259dba2af1ba986e10064197a51da4fa0d84c21efa09ecc34e'),
  @('Sniffnet_Windows_x64.msi', '37da7e813f75a9881a3a7133d60b7e634ac0c97edf7df66e9fc94022ad4f2f00'),
  @('Zulip-5.14.3-x64.msi', '975955cbee2af945e8c4875c99dadddcf9ecc3d7a0a6a3d9ccdfe8c423cffbdc')
)
foreach ($f in $Files) {
  Invoke-WebRequest "http://10.0.2.2:8765/f/$($f[0])" -OutFile "$W\$($f[0])" -UseBasicParsing
  $got = (Get-FileHash "$W\$($f[0])" -Algorithm SHA256).Hash.ToLower()
  if ($got -ne $f[1]) { throw "SHA_MISMATCH $($f[0]): got $got" }
  "FETCH_OK $($f[0]) $got"
}
Set-Content "$Exe.built-from" $ExpectBuilt -Encoding ASCII -NoNewline
Built-From
Std-Check
function Gen {
  param([string]$argline, [int]$secs = 900)
  $id = [guid]::NewGuid().ToString('N').Substring(0, 8); $o = "$W\out\f517-$id.out"; $e = "$W\out\f517-$id.err"
  $t = Get-Date
  $code = Std-Run ('set SHIFT_WINDOWS_MSI_QA=disposable-vm& "' + $Exe + '" ' + $argline + ' > "' + $o + '" 2> "' + $e + '"') $secs
  $text = @(Get-Content $o, $e -ErrorAction SilentlyContinue)
  $global:LastText = ($text -join "`n"); $global:LastCode = $code
  $text | ForEach-Object { "  | $_" }
  "  EXIT=$code SECONDS=$([math]::Round(((Get-Date) - $t).TotalSeconds, 1))"
}
function Gen-Ok {
  param([string]$argline, [string]$pass, [int]$secs = 900)
  Gen $argline $secs
  if ($global:LastCode -ne 0 -or $global:LastText -notmatch $pass) { throw "STEP_FAILED $argline EXIT=$($global:LastCode)" }
  "  OUTCOME pass"
}
$StdApps = "$StdLocal\ShiftAnything\apps"
'### 1 identify: due per utente e uno per macchina, dal contenuto'
Gen-Ok "identify $W\Vikunja.Desktop-v2.8.0.msi" 'IDENTIFIED'
if ($global:LastText -notmatch 'PER_MACHINE False') { throw 'VIKUNJA_SHOULD_BE_PER_USER' }
Gen-Ok "identify $W\NormCap-0.6.0-x86_64-Windows.msi" 'IDENTIFIED'
if ($global:LastText -notmatch 'PER_MACHINE True') { throw 'NORMCAP_SHOULD_BE_PER_MACHINE' }
Gen-Ok "identify $W\Sniffnet_Windows_x64.msi" 'IDENTIFIED'
if ($global:LastText -notmatch 'PER_MACHINE True') { throw 'SNIFFNET_SHOULD_BE_PER_MACHINE' }
"### 2 vikunja (controllo automatico, promette per utente ma scrive per macchina) rifiutato dopo aver girato, niente resta"
Snap f517-before-vikunja
Gen "install vikunja Vikunja msi $W\Vikunja.Desktop-v2.8.0.msi v2.8.0 799544a17624f130eb8892405ad4dbd7c49fe60a01826367a867e3798c968ca6 129032192"
if ($global:LastCode -eq 0) { throw 'MACHINE_WRITING_MSI_INSTALLED' }
if ($global:LastText -notmatch 'wrote for the whole computer') { throw 'MACHINE_WRITING_REFUSAL_WITHOUT_SENTENCE' }
"VIKUNJA_REFUSED_AS_EXPECTED"
"VIKUNJA_FOLDER_LEFT=$(Test-Path -LiteralPath $StdApps\vikunja)"
Snap f517-after-vikunja
Scope f517-before-vikunja f517-after-vikunja
"### 3 normcap (azione schedulata elevata: Copilot GRAVE) rifiutato con frase prima di girare, niente resta"
Snap f517-before-normcap
Gen "install normcap NormCap msi $W\NormCap-0.6.0-x86_64-Windows.msi v0.6.0 3dc7eed6ab1834259dba2af1ba986e10064197a51da4fa0d84c21efa09ecc34e 118881634"
if ($global:LastCode -eq 0) { throw 'PER_MACHINE_MSI_INSTALLED' }
if ($global:LastText -notmatch 'whole computer') { throw 'PER_MACHINE_REFUSAL_WITHOUT_SENTENCE' }
if ($global:LastText -notmatch 'did not run it') { throw 'PER_MACHINE_MSI_RAN' }
"NORMCAP_REFUSED_AS_EXPECTED"
"NORMCAP_FOLDER_LEFT=$(Test-Path -LiteralPath $StdApps\normcap)"
Snap f517-after-normcap
Scope f517-before-normcap f517-after-normcap
"### 4 zulip (ricetta, per utente alle proprieta) solo identificato: secondo la regola dei due tentativi non si prova un terzo install"
Gen-Ok "identify $W\Zulip-5.14.3-x64.msi" 'IDENTIFIED'
if ($global:LastText -notmatch 'PER_MACHINE False') { throw 'ZULIP_SHOULD_BE_PER_USER' }
"### 5 sniffnet (per macchina) rifiutato con frase, senza girare"
Gen "install sniffnet Sniffnet msi $W\Sniffnet_Windows_x64.msi v1.6.0 37da7e813f75a9881a3a7133d60b7e634ac0c97edf7df66e9fc94022ad4f2f00 18268160"
if ($global:LastCode -eq 0) { throw 'PER_MACHINE_MSI_INSTALLED' }
if ($global:LastText -notmatch 'whole computer') { throw 'PER_MACHINE_REFUSAL_WITHOUT_SENTENCE' }
"SNIFFNET_REFUSED_AS_EXPECTED"
"SNIFFNET_FOLDER_LEFT=$(Test-Path -LiteralPath $StdApps\sniffnet)"
"SNIFFNET_RECORD_LEFT=$(Test-Path -LiteralPath $StdApps\..\generic-proof-sniffnet.json)"
"### pulizia dei file della prova (solo percorsi di questa prova)"
Remove-Item -LiteralPath $W\f517-generic.exe, "$W\f517-generic.exe.built-from" -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $W\Vikunja.Desktop-v2.8.0.msi, $W\NormCap-0.6.0-x86_64-Windows.msi, $W\Sniffnet_Windows_x64.msi, $W\Zulip-5.14.3-x64.msi -Force -ErrorAction SilentlyContinue
"### done"
