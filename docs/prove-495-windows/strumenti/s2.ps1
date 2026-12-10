# runner-timeout-secs: 1200
$ErrorActionPreference='Stop'; $ProgressPreference='SilentlyContinue'
. ([scriptblock]::Create([IO.File]::ReadAllText('C:\sq\p495\common.ps1')))
function Rate { (Invoke-RestMethod https://api.github.com/rate_limit -UseBasicParsing).resources.core.remaining }
Get-Process -Name launcherII -ErrorAction SilentlyContinue | Stop-Process -Force
"RATE_BEFORE=$(Rate)"
Std-Ensure
$p = Start-Process -FilePath "$W\launcherII.exe" -Credential $global:W7Cred -LoadUserProfile -WorkingDirectory $W -PassThru
"LAUNCHED II pid=$($p.Id) $(Get-Date -Format o)"
Start-Sleep 60
$ed = $null
for ($i = 0; $i -lt 40 -and -not $ed; $i++) { $root = Uia-Root 'launcherII'; if ($root) { $ed = $root.FindFirst($TS::Descendants, (New-Object $PC($A::ControlTypeProperty, [System.Windows.Automation.ControlType]::Edit))) }; if (-not $ed) { Start-Sleep 3 } }
if (-not $ed) { 'NO_SEARCH_BOX'; return }
$ed.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).SetValue('SingBox'); Start-Sleep 5
Win; Shot 'p495-win-1-prima.png'
$root = Uia-Root 'launcherII'
$b = Uia-After $root 'GUI.for.SingBox' 'Update'
if (-not $b) { 'NO_UPDATE_BUTTON'; (Uia-Buttons $root | % { "BTN [$($_.Current.Name)]" }); return }
'UPDATE_BUTTON_PRESENT'
"INVOKE Update (UI Automation, nessun clic del mouse) $(Get-Date -Format o)"
Uia-Invoke $b
$ok = Uia-WaitButton 'launcherII' 'Approve' 40
if (-not $ok) { 'NO_APPROVE_DIALOG'; return }
Win; Shot 'p495-win-2-conferma.png'
"INVOKE Approve $(Get-Date -Format o)"
Uia-Invoke $ok
for ($i = 0; $i -lt 30; $i++) { Start-Sleep 4; $m = Get-Content "$L\installed.json" -Raw | ConvertFrom-Json; $v = $m.apps.'gui-for-singbox'.version; if ($v -ne '1.28.1') { "t=$($i*4)s version=$v"; break } }
Start-Sleep 6; Win; Shot 'p495-win-3-dopo.png'
$m = Get-Content "$L\installed.json" -Raw | ConvertFrom-Json; "RECORD_VERSION=$($m.apps.'gui-for-singbox'.version)"
(Get-Content "$L\windows-generic.json" -Raw | ConvertFrom-Json).'gui-for-singbox' | Format-List | Out-String
$d = "$L\apps\gui-for-singbox"
"USERDATA_SHA256_AFTER=$((Get-FileHash "$d\data\impostazioni-prova.json" -Algorithm SHA256 -ErrorAction SilentlyContinue).Hash.ToLower())  (prima: ae6f5641f31a20da7f91b8720005fad6975c6a73bd04dc10ae9170d2fb5b9552)"
Get-ChildItem $d -File | % { "FILE $($_.Name) $($_.Length) sha256=$((Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower())" }
"RATE_AFTER=$(Rate)"
