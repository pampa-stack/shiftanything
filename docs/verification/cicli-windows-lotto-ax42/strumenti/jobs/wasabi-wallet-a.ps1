$App = 'wasabi-wallet'; $Proc = 'wassabee'; $Exes = @('C:\Program Files\WasabiWallet\wassabee.exe'); $Names = @('Wasabi Wallet'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, 'v2.8.4'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
