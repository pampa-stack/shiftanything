# runner-timeout-secs: 1800
# Case 5 of the #484 proof: the VM stands still for about 10 minutes between two looks; what Windows writes by itself in that time.
# Two looks: (a) the launcher's own reading (measure_machine_state, 2 rounds, gap @@GAP@@ s) as the standard user W7Std, which prints what its comparison
# sees differ (what would refuse an honest install); (b) a plain file listing of the machine's areas as the job's token (elevated), before and after,
# which sees every file including the ones the code leaves out, so the extensions can be counted. Then who may write in the Defender folders.
$ErrorActionPreference='Stop'
$Exe='C:\sq\w7\measure@@N@@.exe'; $ExpectBuilt='@@BUILT@@'
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\w7\w7common.ps1')))
Built-From
$null = Std-Ensure
function Look([string]$name) {
  $areas = @($env:ProgramData, $env:ProgramFiles, ${env:ProgramFiles(x86)}, "$env:PUBLIC")
  $rows = foreach ($a in $areas) { Get-ChildItem -LiteralPath $a -Recurse -Force -File -ErrorAction SilentlyContinue | ForEach-Object { '{0}|{1}|{2}' -f $_.FullName.ToLower(), $_.Length, $_.LastWriteTimeUtc.Ticks } }
  $rows | Sort-Object | Set-Content "$W\idle-$name.txt" -Encoding UTF8
  "LOOK $name files=$(@($rows).Count) at $(Get-Date -Format o)"
}
Look 'A'
$o = "$W\out\idle-measure.out"; $e = "$W\out\idle-measure.err"; Remove-Item $o, $e -ErrorAction SilentlyContinue
$t = Get-Date
$code = Std-Run ('set SHIFT_WINDOWS_MSI_QA=disposable-vm& "' + $Exe + '" 2 @@GAP@@ > "' + $o + '" 2> "' + $e + '"') 1700
"MEASURE_EXIT=$code WALL_SECONDS=$([math]::Round(((Get-Date) - $t).TotalSeconds, 1))"
Get-Content $o, $e -ErrorAction SilentlyContinue
Look 'B'
$a = @{}; Get-Content "$W\idle-A.txt" | ForEach-Object { $p = $_.Split('|'); $a[$p[0]] = $p[1] + '|' + $p[2] }
$b = @{}; Get-Content "$W\idle-B.txt" | ForEach-Object { $p = $_.Split('|'); $b[$p[0]] = $p[1] + '|' + $p[2] }
$ch = @()
foreach ($k in $b.Keys) { if (-not $a.ContainsKey($k)) { $ch += [pscustomobject]@{ What = 'added'; Path = $k } } elseif ($a[$k] -ne $b[$k]) { $ch += [pscustomobject]@{ What = 'changed'; Path = $k } } }
foreach ($k in $a.Keys) { if (-not $b.ContainsKey($k)) { $ch += [pscustomobject]@{ What = 'gone'; Path = $k } } }
"FILE_CHANGES_TOTAL=$($ch.Count) (added $(@($ch | ? What -eq 'added').Count), changed $(@($ch | ? What -eq 'changed').Count), gone $(@($ch | ? What -eq 'gone').Count))"
"### by folder (the first 4 parts of the path) and extension"
$ch | ForEach-Object { $parts = $_.Path.Split('\'); $dir = ($parts | Select-Object -First ([Math]::Min(5, $parts.Count - 1))) -join '\'; [pscustomobject]@{ Dir = $dir; Ext = ([IO.Path]::GetExtension($_.Path)); What = $_.What } } |
  Group-Object Dir, Ext, What | Sort-Object Count -Descending | ForEach-Object { '{0,5}  {1}' -f $_.Count, $_.Name } | Select-Object -First 80
"### every changed path (up to 150)"
$ch | Select-Object -First 150 | ForEach-Object { $_.What + ' ' + $_.Path }
"### who may write in the Defender folders (icacls, then a real write as the standard user W7Std)"
foreach ($d in 'Platform', 'Definition Updates', 'Scans', 'Quarantine') {
  $p = "C:\ProgramData\Microsoft\Windows Defender\$d"
  "--- $p"; icacls $p
  $f = "$p\w7-write-test.txt"; $r = "$W\out\wtest.txt"; Remove-Item $r -ErrorAction SilentlyContinue
  $c = Std-Run ('(echo x > "' + $f + '") > "' + $r + '" 2>&1') 60
  "STD_USER_WRITE $d exit=$c $((Get-Content $r -ErrorAction SilentlyContinue) -join ' ') file_exists=$(Test-Path -LiteralPath $f)"
  if (Test-Path -LiteralPath $f) { Remove-Item -LiteralPath $f -Force; 'removed my test file' }
}
foreach ($p in 'C:\ProgramData\Microsoft\Windows\WER', 'C:\ProgramData\Whesvc\pool_tags_summary', 'C:\ProgramData\Microsoft\Windows\AppRepository', 'C:\ProgramData\USOPrivate') { "--- $p"; icacls $p }
"WHOAMI_ADMIN=$([bool]([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole('Administrators')) (this job's token)"
