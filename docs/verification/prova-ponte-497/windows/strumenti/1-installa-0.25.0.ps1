# runner-timeout-secs: 900
$ErrorActionPreference='Stop'; $ProgressPreference='SilentlyContinue'
$W='C:\sq\w7'; New-Item -ItemType Directory -Force $W, "$W\out" | Out-Null
Invoke-WebRequest "http://10.0.2.2:8765/f/w7-common.ps1" -OutFile "$W\w7common.ps1" -UseBasicParsing
Invoke-WebRequest "http://10.0.2.2:8765/f/p497-setup25.exe" -OutFile "$W\setup25.exe" -UseBasicParsing
$h = (Get-FileHash "$W\setup25.exe" -Algorithm SHA256).Hash.ToLower(); "SETUP_SHA256=$h (SHA256SUMS of v0.25.0: 61c638ac9a91c0d19abb75355393a0e5bf3dd8868af506457011ce9853849a77)"
$Exe='x'; $ExpectBuilt='x'; $App='x'; $Proc='x'; $Exes=@(); $Names=@(); $Prefix=$null; $Extra=@(); $Like='x'; $ForceClose=$false; $Also=@()
. ([scriptblock]::Create([IO.File]::ReadAllText("$W\w7common.ps1")))
Std-Ensure
"STD_USER_READY $StdUser"
"BEFORE keys: " + ((Std-Uninstall-Keys | % { $_.Key + '/' + $_.DisplayName }) -join '; ')
$t = Get-Date
$code = Std-Run ('"' + "$W\setup25.exe" + '" /S') 600
"SETUP_EXIT=$code SECONDS=$([math]::Round(((Get-Date) - $t).TotalSeconds,1))"
"AFTER keys: " + ((Std-Uninstall-Keys | % { $_.Key + '/' + $_.DisplayName }) -join '; ')
Get-ChildItem "$StdLocal\Programs" -Recurse -Depth 3 -ErrorAction SilentlyContinue | Select-Object -First 40 | % { $_.FullName }
