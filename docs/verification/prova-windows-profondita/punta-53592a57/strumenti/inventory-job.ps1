# Case 5, second half: which file extensions are in the folders the code lists as quiet, right now (read only). A folder that is not there is said so.
$ErrorActionPreference='Continue'
foreach ($f in 'Whesvc\pool_tags_summary','Microsoft\Windows\AppRepository','Microsoft\EdgeUpdate\Log','Microsoft\User Account Pictures','Microsoft\Windows Defender','Microsoft\Windows\WER','Microsoft\Network\Downloader','Microsoft\Search\Data','Microsoft\Diagnosis','USOPrivate','USOShared') {
  $p = "C:\ProgramData\$f"
  if (-not (Test-Path -LiteralPath $p)) { "== $f : not on this machine"; continue }
  $files = @(Get-ChildItem -LiteralPath $p -Recurse -Force -File -ErrorAction SilentlyContinue)
  $exts = $files | Group-Object { $n = $_.Name; $i = $n.LastIndexOf('.'); if ($i -le 0) { '(none)' } else { $n.Substring($i + 1).ToLower() } } | Sort-Object Count -Descending | ForEach-Object { "$($_.Name)=$($_.Count)" }
  "== $f : $($files.Count) files; extensions (the part after the LAST dot, as the launcher's code reads it): $($exts -join ' ')"
}
