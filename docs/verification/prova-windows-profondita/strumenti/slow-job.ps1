# A well-behaved but slow stand-in setup (30 s, writes only into the account's folder) started 10 s before Windows' own periodic write
# (ProgramData\Whesvc\pool_tags_summary, a new file every 31 minutes): does the machine comparison call that the setup's doing?
$ErrorActionPreference='Stop'
$Exe='C:\sq\w7\generic1.exe'; $ExpectBuilt='@@BUILT@@'
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\w7\w7common.ps1')))
Built-From
$Setup = "$W\hostile-setup.exe"; $Sha = (Get-FileHash $Setup -Algorithm SHA256).Hash.ToLower(); $Size = (Get-Item $Setup).Length
"STAND_IN_SETUP sha256=$Sha bytes=$Size"
$Probe = 'C:\ProgramData\w7probe'; $Folder = "$StdLocal\ShiftAnything\apps\w7hostile"
Remove-Item "$Probe\arm.txt", "$Probe\dropped.txt", "$Probe\slow.txt" -ErrorAction SilentlyContinue
if (Test-Path -LiteralPath $Folder) { Remove-Item -LiteralPath $Folder -Recurse -Force; 'REMOVED_LEFTOVER_FOLDER' }
function Gen {
  param([string]$argline)
  $id = [guid]::NewGuid().ToString('N').Substring(0, 8); $o = "$W\out\g-$id.out"; $e = "$W\out\g-$id.err"
  $t = Get-Date
  $code = Std-Run ('set SHIFT_WINDOWS_MSI_QA=disposable-vm& "' + $Exe + '" ' + $argline + ' > "' + $o + '" 2> "' + $e + '"') 900
  Get-Content $o, $e -ErrorAction SilentlyContinue
  "EXIT=$code SECONDS=$([math]::Round(((Get-Date) - $t).TotalSeconds, 1)) STARTED_UTC=$($t.ToUniversalTime().ToString('HH:mm:ss'))"
}
$newest = Get-ChildItem 'C:\ProgramData\Whesvc\pool_tags_summary' -File | Sort-Object LastWriteTimeUtc | Select-Object -Last 1
$next = $newest.LastWriteTimeUtc.AddMinutes(31)
while ($next -lt (Get-Date).ToUniversalTime().AddSeconds(15)) { $next = $next.AddMinutes(31) }
"NEWEST_FILE $($newest.Name) at $($newest.LastWriteTimeUtc.ToString('HH:mm:ss.fff'))Z; expected next write at about $($next.ToString('HH:mm:ss'))Z (31-minute rhythm)"
$wait = ($next.AddSeconds(-10) - (Get-Date).ToUniversalTime()).TotalSeconds
"WAITING_SECONDS=$([int]$wait)"
Start-Sleep -Seconds ([int][Math]::Max(0, $wait))
Set-Content -Path "$Probe\slow.txt" -Value '30' -Encoding ASCII
"### slow honest setup (30 s) across the expected write"
Gen "install w7hostile W7Hostile nsis $Setup w7-1 $Sha $Size"
"STATE account_folder_exists=$(Test-Path $Folder)"
"NEW_FILES_IN_WHESVC_SINCE_START: " + ((Get-ChildItem 'C:\ProgramData\Whesvc\pool_tags_summary' -File | Where-Object { $_.LastWriteTimeUtc -gt $newest.LastWriteTimeUtc } | ForEach-Object { $_.Name }) -join ', ')
Remove-Item "$Probe\slow.txt" -Force
"### the same setup again, fast, right after (no write expected in the next seconds)"
Gen "install w7hostile W7Hostile nsis $Setup w7-1 $Sha $Size"
Gen "remove w7hostile W7Hostile"
"STATE account_folder_exists=$(Test-Path $Folder)"
