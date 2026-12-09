$ErrorActionPreference = 'Stop'
$sha = '40d15932ca5fece38317101e40ec1c26df9df2bb'
$version = '0.27.1'
$relay = 'http://10.0.2.2:8765'
$env:PATH = 'C:\sq\tauri;C:\sq\mingit\cmd;C:\sq\cargo\bin;' + $env:PATH
$work = "C:\sq\nsis0271-$($sha.Substring(0,8))-$(Get-Date -Format yyyyMMddHHmmss)"
$checkout = Join-Path $work 'checkout'
$out = Join-Path $work 'out'
$bundle = Join-Path $work 'source.bundle'
$keyfile = Join-Path $work 'updater-public-key.txt'
$buildlog = Join-Path $work 'build.log'
New-Item -ItemType Directory -Path $work | Out-Null
& curl.exe -fsS -o $bundle "$relay/f/rel0271-source.bundle"
if ($LASTEXITCODE -ne 0) { throw 'SOURCE_DOWNLOAD_FAILED' }
if ((Get-FileHash -LiteralPath $bundle -Algorithm SHA256).Hash.ToLowerInvariant() -ne '2cd0b7973b3f740e9e5bd2ed3ec33eac4b898e2ba7c0a9a9165a9b0802eaa3c1') { throw 'SOURCE_BUNDLE_HASH_MISMATCH' }
& curl.exe -fsS -o $keyfile "$relay/f/rel0271-public-key.txt"
if ($LASTEXITCODE -ne 0) { throw 'PUBLIC_KEY_DOWNLOAD_FAILED' }
if ((Get-FileHash -LiteralPath $keyfile -Algorithm SHA256).Hash.ToLowerInvariant() -ne '551778c2ac2946497fb34e06823066731f2ad1e90e762dbfa52c6e8acaec016e') { throw 'PUBLIC_KEY_HASH_MISMATCH' }
Get-Command git.exe -ErrorAction Stop | Out-Null
$ErrorActionPreference = 'Continue'
& git.exe clone -q -c core.longpaths=true -c core.autocrlf=false --no-checkout $bundle $checkout
if ($LASTEXITCODE -ne 0) { throw 'SOURCE_CLONE_FAILED' }
& git.exe -C $checkout checkout --detach $sha
if ($LASTEXITCODE -ne 0) { throw 'SOURCE_CHECKOUT_FAILED' }
$head = & git.exe -C $checkout rev-parse HEAD
if ($LASTEXITCODE -ne 0 -or $head -ne $sha) { throw 'SOURCE_HEAD_MISMATCH' }
$dirty = & git.exe -C $checkout status --porcelain
if ($LASTEXITCODE -ne 0 -or $dirty) { throw 'SOURCE_CHECKOUT_DIRTY' }
$ErrorActionPreference = 'Stop'
$env:CARGO_HOME = 'C:\sq\cargo'
$env:RUSTUP_HOME = 'C:\sq\rustup'
$env:CARGO_TARGET_DIR = Join-Path $checkout 'target'
$env:CARGO_BUILD_JOBS = '6'
$env:SHIFT_LAUNCHER_UPDATE_ENDPOINT = 'https://github.com/pampa-stack/shiftanything/releases/latest/download/latest.json'
$env:SHIFT_LAUNCHER_UPDATE_PUBKEY = [IO.File]::ReadAllText($keyfile).Trim()
foreach ($name in @('TAURI_SIGNING_PRIVATE_KEY','TAURI_SIGNING_PRIVATE_KEY_PATH','TAURI_SIGNING_PRIVATE_KEY_PASSWORD',
 'SHIFT_WINDOWS_SIGN_JSIGN','SHIFT_WINDOWS_SIGN_JSIGN_SHA256','SHIFT_WINDOWS_SIGN_STORETYPE','SHIFT_WINDOWS_SIGN_KEYSTORE',
 'SHIFT_WINDOWS_SIGN_ALIAS','SHIFT_WINDOWS_SIGN_STOREPASS','SHIFT_WINDOWS_SIGN_TSAURL','SHIFT_WINDOWS_SIGN_SUBJECT','SHIFT_WINDOWS_SIGN_KEYPASS')) {
 [Environment]::SetEnvironmentVariable($name, $null, 'Process')
}
$cmd = Join-Path $work 'run-build.cmd'
$script = @"
@echo off
call C:\VSCommunity\VC\Auxiliary\Build\vcvars64.bat >nul
if errorlevel 1 exit /b 1
powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$checkout\packaging\windows\release-nsis.ps1" -SourceCommit $sha -Authenticode off -OutputDirectory "$out" > "$buildlog" 2>&1
exit /b %ERRORLEVEL%
"@
[IO.File]::WriteAllText($cmd, $script, [Text.Encoding]::ASCII)
$build = Start-Process cmd.exe -ArgumentList @('/c', "`"$cmd`"") -PassThru -NoNewWindow
$null = $build.Handle
while (-not $build.WaitForExit(30000)) {
  $tail = if (Test-Path $buildlog) { (Get-Content $buildlog -Tail 8 | Out-String) } else { 'BUILD_STARTING' }
  $body = [Text.Encoding]::UTF8.GetBytes("BUILD_RUNNING commit=$sha`n$tail")
  try { Invoke-RestMethod -Method Put -Uri "$relay/out/rel0271-nsis-progress" -Body $body -ContentType 'application/octet-stream' -TimeoutSec 15 | Out-Null } catch { }
}
$build.WaitForExit()
$logtext = if (Test-Path $buildlog) { Get-Content $buildlog -Raw } else { '' }
if ($build.ExitCode -ne 0) { throw "NSIS_BUILD_FAILED exit=$($build.ExitCode)`n$logtext" }
$receiptPath = Join-Path $out 'windows-receipt.json'
$receipt = Get-Content -LiteralPath $receiptPath -Raw | ConvertFrom-Json
if ($receipt.commit -ne $sha -or $receipt.version -ne $version -or $receipt.product -ne 'ShiftAnything' -or $receipt.authenticode -ne 'off' -or $receipt.file -ne "ShiftAnything-$version-windows-x64-setup.exe") { throw 'RECEIPT_MISMATCH' }
$setup = Join-Path $out $receipt.file
$exe = Join-Path $checkout 'target\x86_64-pc-windows-msvc\release\ShiftAnything.exe'
foreach ($file in @($setup, $exe)) {
  $info = (Get-Item -LiteralPath $file).VersionInfo
  if ($info.ProductName -ne 'ShiftAnything' -or $info.ProductVersion -ne $version) { throw "PRODUCT_VERSION_MISMATCH $file" }
  if ((Get-AuthenticodeSignature -LiteralPath $file).Status -ne 'NotSigned') { throw "EXPECTED_UNSIGNED_ARTIFACT $file" }
}
$exeText = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($exe))
if (-not $exeText.Contains('dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDlCRUFEQTZBMUY1OTcxQ0MKUldUTWNWa2ZhdHJxbTBJSTNoM1dPakxrRk9hUGRoWVVQY21zTWZrcVY0TVdwVWxhOVJIZkw5STUK')) { throw 'NEW_PUBKEY_NOT_COMPILED' }
if ($exeText.Contains('dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDI1MDdBRkEwNTc5MEM5RkIKUldUN3laQlhvSzhISlhpRzFtNE9LMldqaUJvTnAvY0hSd2ZoajhqUHRqMlhSMFdrcmFjVWZKejIK')) { throw 'OLD_PUBKEY_COMPILED' }
"PUBKEY_NEW_COMPILED=9BEADA6A1F5971CC OLD_ABSENT"
$hash = (Get-FileHash -LiteralPath $setup -Algorithm SHA256).Hash.ToLowerInvariant()
if ($hash -ne $receipt.sha256 -or (Get-Item -LiteralPath $setup).Length -ne $receipt.size) { throw 'SETUP_HASH_OR_SIZE_MISMATCH' }
& curl.exe -fsS -X PUT --data-binary "@$setup" "$relay/up/rel0271-nsis-setup.exe"
if ($LASTEXITCODE -ne 0) { throw 'SETUP_UPLOAD_FAILED' }
& curl.exe -fsS -X PUT --data-binary "@$receiptPath" "$relay/up/rel0271-nsis-windows-receipt.json"
if ($LASTEXITCODE -ne 0) { throw 'RECEIPT_UPLOAD_FAILED' }
"PASS commit=$sha version=$version file=$($receipt.file) size=$($receipt.size) sha256=$hash authenticode=off"
"GUEST_OUTPUT=$out"
