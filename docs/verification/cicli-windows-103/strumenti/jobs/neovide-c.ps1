$App = 'neovide'; $Proc = 'neovide'; $Exes = @('C:\Program Files\Neovide\neovide.exe'); $Names = @('Neovide'); $Prefix = $null
. C:\sq\w103\common103.ps1
# Neovide needs Neovim (https://neovide.dev/installation.html): the official 0.12.6 archive, on PATH for this job only.
$env:PATH = "C:\sq\w103\nvim\nvim-win64\bin;$env:PATH"; "NVIM $((Get-Command nvim -ErrorAction SilentlyContinue).Source)"
Close-App
V uninstall
Check
# The runner keeps $env:PATH between jobs: take Neovim off it again.
$env:PATH = ($env:PATH -split ';' | Where-Object { $_ -ne 'C:\sq\w103\nvim\nvim-win64\bin' }) -join ';'; "NVIM_ON_PATH=$([bool](Get-Command nvim -ErrorAction SilentlyContinue))"
