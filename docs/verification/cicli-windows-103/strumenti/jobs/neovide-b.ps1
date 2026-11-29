$App = 'neovide'; $Proc = 'neovide'; $Exes = @('C:\Program Files\Neovide\neovide.exe'); $Names = @('Neovide'); $Prefix = $null
. C:\sq\w103\common103.ps1
# Neovide needs Neovim (https://neovide.dev/installation.html): the official 0.12.6 archive, on PATH for this job only.
$env:PATH = "C:\sq\w103\nvim\nvim-win64\bin;$env:PATH"; "NVIM $((Get-Command nvim -ErrorAction SilentlyContinue).Source)"
Close-App
V update, '0.17.5'
"### signature"; foreach ($x in $Exes) { if (Test-Path $x) { Get-AuthenticodeSignature $x | Select-Object Path, Status, @{n='Signer';e={$_.SignerCertificate.Subject}} | Format-List | Out-String -Width 250 } }
V launch
Start-Sleep 25
"### open new"; Procs
Win
