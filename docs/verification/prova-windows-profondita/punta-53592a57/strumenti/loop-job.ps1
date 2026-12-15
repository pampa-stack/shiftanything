# runner-timeout-secs: 1800
# How often an HONEST install is refused for what Windows writes by itself: the control stand-in setup (writes only in the account's folder, takes 3 s)
# is installed and removed 30 times, 20 s apart, as the standard user W7Std. Each refusal is listed with the path it names.
$ErrorActionPreference='Stop'
$Exe='C:\sq\w7\generic@@N@@.exe'; $ExpectBuilt='@@BUILT@@'
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\w7\w7common.ps1')))
Built-From
$null = Std-Ensure
$Setup = "$W\hostile-setup.exe"; $Sha = (Get-FileHash $Setup -Algorithm SHA256).Hash.ToLower(); $Size = (Get-Item $Setup).Length
$Probe = 'C:\ProgramData\w7probe'; foreach ($f in 'arm.txt','dropped.txt','child.txt','child-dropped.txt','quiet.txt') { Remove-Item -LiteralPath "$Probe\$f" -Force -ErrorAction SilentlyContinue }
Set-Content "$Probe\slow.txt" '3' -Encoding ASCII
$Folder = "$StdLocal\ShiftAnything\apps\w7hostile"
function Gen([string]$argline) {
  $id = [guid]::NewGuid().ToString('N').Substring(0, 8); $o = "$W\out\g-$id.out"; $e = "$W\out\g-$id.err"
  $code = Std-Run ('set SHIFT_WINDOWS_MSI_QA=disposable-vm& "' + $Exe + '" ' + $argline + ' > "' + $o + '" 2> "' + $e + '"') 900
  $global:LastText = (@(Get-Content $o, $e -ErrorAction SilentlyContinue) -join "`n"); $global:LastCode = $code
}
$ok = 0; $refused = 0
for ($i = 1; $i -le 30; $i++) {
  Gen "install w7hostile W7Hostile nsis $Setup w7-1 $Sha $Size"
  if ($global:LastCode -eq 0 -and $global:LastText -match 'PASS install') { $ok++; Gen 'remove w7hostile W7Hostile'; "ROUND $i INSTALLED" }
  else { $refused++; $m = [regex]::Match($global:LastText, 'computer \(([^)]*)\)'); "ROUND $i REFUSED $($m.Groups[1].Value) | folder_left=$(Test-Path -LiteralPath $Folder)"; if (Test-Path -LiteralPath $Folder) { Remove-Item -LiteralPath $Folder -Recurse -Force } }
  Start-Sleep 20
}
Remove-Item -LiteralPath "$Probe\slow.txt" -Force -ErrorAction SilentlyContinue
"TOTAL installed=$ok refused=$refused of 30"
