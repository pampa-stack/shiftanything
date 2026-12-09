$ErrorActionPreference = 'Stop'
$a = [IO.File]::ReadAllBytes((Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'ShiftAnything\ShiftAnything.exe'))
$b = [IO.File]::ReadAllBytes('C:\sq\nsis0271-40d15932-20261209093338\checkout\target\x86_64-pc-windows-msvc\release\ShiftAnything.exe')
"LEN installed=$($a.Length) build=$($b.Length)"
$d = @(); for ($i = 0; $i -lt [Math]::Min($a.Length, $b.Length); $i++) { if ($a[$i] -ne $b[$i]) { $d += $i } }
"DIFF_BYTES=$($d.Count) OFFSETS=$($d -join ',')"
if ($d.Count -gt 0) { $s = [Math]::Max(0, $d[0] - 24); "INSTALLED_CTX=$([Text.Encoding]::ASCII.GetString($a, $s, 40))"; "BUILD_CTX=$([Text.Encoding]::ASCII.GetString($b, $s, 40))" }
"END"
