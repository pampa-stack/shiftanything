@echo off
rem Fake hanging setup for #512 with no children: the job is empty after the end,
rem so the answer says the job was empty (the one case that may say nothing was kept).
ping -n 600 127.0.0.1 >nul
