@echo off
rem Fake hanging setup for #512: steady children in its own job (heavy CLR sleepers plus
rem pings), then hangs itself. The launcher ends the whole job after the time limit;
rem reaping heavier processes takes the system a moment, so the grace looks must still
rem see them and refuse with their names.
for /L %%i in (1,1,15) do start /b "" powershell -NoProfile -Command "Start-Sleep 600" >nul 2>&1
for /L %%i in (1,1,50) do start /b "" ping -n 600 127.0.0.1 >nul
tasklist /fi "imagename eq powershell.exe" /fo csv 2>nul | find /i /c "powershell.exe" > C:\sq\w7\out\hung-ps.txt
tasklist /fi "imagename eq ping.exe" /fo csv 2>nul | find /i /c "ping.exe" > C:\sq\w7\out\hung-children.txt
ping -n 600 127.0.0.1 >nul
