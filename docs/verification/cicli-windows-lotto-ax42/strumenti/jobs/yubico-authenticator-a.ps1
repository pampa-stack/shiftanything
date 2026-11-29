$App = 'yubico-authenticator'; $Proc = 'authenticator'; $Exes = @('C:\Program Files\Yubico\Yubico Authenticator\authenticator.exe'); $Names = @('Yubico Authenticator'); $Prefix = $null
. C:\sq\wax\common-ax42.ps1
V detect
V install, '7.5.0'
"### marker"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; "MARKER_WRITTEN $marker"
V launch
Start-Sleep 25
"### open old"; Procs
Win
