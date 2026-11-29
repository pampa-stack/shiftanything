$App = 'neovide'; $Proc = 'neovide'; $Exes = @('C:\Program Files\Neovide\neovide.exe'); $Names = @('Neovide'); $Prefix = $null
. C:\sq\w103\common103.ps1
# Neovide needs Neovim (https://neovide.dev/installation.html): the official 0.12.6 archive, on PATH for this job only.
$env:PATH = "C:\sq\w103\nvim\nvim-win64\bin;$env:PATH"; "NVIM $((Get-Command nvim -ErrorAction SilentlyContinue).Source)"
V detect
V install, '0.17.4'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
