New-Item -ItemType Directory -Force C:\sq\w103\nvim | Out-Null
& curl.exe -fsSL -o C:\sq\w103\nvim\nvim-win64.zip https://github.com/neovim/neovim/releases/download/v0.12.6/nvim-win64.zip; "CURL=$LASTEXITCODE"
$h = (Get-FileHash C:\sq\w103\nvim\nvim-win64.zip -Algorithm SHA256).Hash.ToLower()
"NVIM_ZIP bytes=$((Get-Item C:\sq\w103\nvim\nvim-win64.zip).Length) sha256=$h"
if ($h -eq '4e12b7103b601ffc8f25954b4da100f339faa73dccb69a5b135e897fa3d893ed') { Expand-Archive -Force C:\sq\w103\nvim\nvim-win64.zip C:\sq\w103\nvim; "NVIM_DIGEST_MATCH"; & C:\sq\w103\nvim\nvim-win64\bin\nvim.exe --version | Select-Object -First 1 } else { 'NVIM_DIGEST_MISMATCH' }
