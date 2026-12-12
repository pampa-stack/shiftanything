# Coda della prova #517: solo identify zulip e rifiuto sniffnet (il resto e dimostrato).
$ErrorActionPreference='Stop'
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\sq\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\sq\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A' }
'GUARD_OK vm-a ' + $env:COMPUTERNAME
$W = 'C:\sq\w7'
$Exe = "$W\f517-generic.exe"
$ExpectBuilt = 'f517 b042759f launcher-binary-sha256=4116296cd8d61860a30c4f61e449c9e97291bb5f0314d3f5d1bc3e813257e103'
if ((Get-FileHash 'C:\sq\w7\w7common.ps1' -Algorithm SHA256).Hash.ToLower() -ne 'c1f4824fd9e652e01bc7801f614a348ea32e90c74e0d0ceaeb82b9d5e1da9611') { throw 'COMMON_SHA_MISMATCH' }
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\w7\w7common.ps1')))
$Files = @(
  @('f517-generic.exe', '4116296cd8d61860a30c4f61e449c9e97291bb5f0314d3f5d1bc3e813257e103'),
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
"### 4 zulip identificato per utente"
Gen-Ok "identify $W\Zulip-5.14.3-x64.msi" 'IDENTIFIED'
if ($global:LastText -notmatch 'PER_MACHINE False') { throw 'ZULIP_SHOULD_BE_PER_USER' }
"### 5 sniffnet (per macchina) rifiutato con frase, senza girare"
Snap f517-before-sniffnet
Gen "install sniffnet Sniffnet msi $W\Sniffnet_Windows_x64.msi v1.6.0 37da7e813f75a9881a3a7133d60b7e634ac0c97edf7df66e9fc94022ad4f2f00 18268160"
if ($global:LastCode -eq 0) { throw 'PER_MACHINE_MSI_INSTALLED' }
if ($global:LastText -notmatch 'whole computer') { throw 'PER_MACHINE_REFUSAL_WITHOUT_SENTENCE' }
"SNIFFNET_REFUSED_AS_EXPECTED"
"SNIFFNET_FOLDER_LEFT=$(Test-Path -LiteralPath $StdApps\sniffnet)"
Snap f517-after-sniffnet
Scope f517-before-sniffnet f517-after-sniffnet
"### pulizia dei file della prova (solo percorsi di questa prova)"
Remove-Item -LiteralPath $W\f517-generic.exe, "$W\f517-generic.exe.built-from" -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $W\Vikunja.Desktop-v2.8.0.msi, $W\NormCap-0.6.0-x86_64-Windows.msi, $W\Sniffnet_Windows_x64.msi, $W\Zulip-5.14.3-x64.msi -Force -ErrorAction SilentlyContinue
'### done'
