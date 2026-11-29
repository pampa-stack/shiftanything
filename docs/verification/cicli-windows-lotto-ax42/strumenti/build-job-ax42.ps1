New-Item -ItemType Directory -Force C:\sq\wax | Out-Null
Remove-Item -Recurse -Force C:\sq\wax\src -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force C:\sq\wax\src | Out-Null
Invoke-WebRequest http://10.0.2.2:8765/f/src-ax42.tar -OutFile C:\sq\wax\src-ax42.tar
& tar.exe -xf C:\sq\wax\src-ax42.tar -C C:\sq\wax\src
# The guest clock runs in another zone than the files' UTC times: touch them, or cargo sees them as older than its last build.
$now = Get-Date; Get-ChildItem C:\sq\wax\src -Recurse -File -Force | ForEach-Object { $_.LastWriteTime = $now }
Invoke-WebRequest http://10.0.2.2:8765/f/build-ax42.cmd -OutFile C:\sq\wax\build-ax42.cmd
Start-Process cmd.exe -ArgumentList '/c','C:\sq\wax\build-ax42.cmd > C:\sq\wax\build.log 2>&1' -WindowStyle Hidden
"started"; Get-ChildItem C:\sq\wax\src | Select-Object Name | Out-String
