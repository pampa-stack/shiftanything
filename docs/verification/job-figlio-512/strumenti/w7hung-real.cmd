@echo off
rem Fake hanging setup for the real-timing proof of #512: steady children in its own job
rem (CLR sleepers plus pings, all longer than the half hour), then hangs itself past the
rem half hour. The launcher ends the whole job after 1800 s; the grace must still see
rem whoever is being reaped and refuse with their names.
for /L %%i in (1,1,15) do start /b "" powershell -NoProfile -Command "Start-Sleep 2000" >nul 2>&1
for /L %%i in (1,1,50) do start /b "" ping -n 2100 127.0.0.1 >nul
tasklist /fi "imagename eq powershell.exe" /fo csv 2>nul | find /i /c "powershell.exe" > C:\sq\w7\out\hung-ps.txt
tasklist /fi "imagename eq ping.exe" /fo csv 2>nul | find /i /c "ping.exe" > C:\sq\w7\out\hung-children.txt
ping -n 2100 127.0.0.1 >nul
