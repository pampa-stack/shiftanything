# Read only: what Windows itself writes under ProgramData / Program Files while nobody installs anything (the noise the machine comparison of #484 has to live with).
$ErrorActionPreference='Continue'
"NOW_UTC=$((Get-Date).ToUniversalTime().ToString('o'))"
"### C:\ProgramData\whesvc (files with their dates)"
Get-ChildItem 'C:\ProgramData\whesvc' -Recurse -Force -ErrorAction SilentlyContinue | Sort-Object LastWriteTimeUtc | Select-Object -Last 25 | ForEach-Object { "{0:o} {1} {2}" -f $_.LastWriteTimeUtc, $_.Length, $_.FullName.Substring(3) }
"WHESVC_FILES=$(@(Get-ChildItem 'C:\ProgramData\whesvc' -Recurse -File -Force -ErrorAction SilentlyContinue).Count)"
"### what changed under the three folders in the last 3 hours, by top-level folder below the base"
foreach ($base in $env:ProgramFiles, ${env:ProgramFiles(x86)}, $env:ProgramData) {
  $cut = (Get-Date).AddHours(-3)
  Get-ChildItem $base -Recurse -Force -File -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -ge $cut } |
    ForEach-Object { $rel = $_.FullName.Substring($base.Length + 1); $parts = $rel.Split('\'); "$base|" + ($parts[0..([Math]::Min(2, $parts.Count - 2))] -join '\') } |
    Group-Object | Sort-Object Count -Descending | Select-Object -First 15 | ForEach-Object { "{0,5}  {1}" -f $_.Count, $_.Name }
}
