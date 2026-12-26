@echo off
chcp 65001 >nul
cd /d "%~dp0"
voxloom-spike.exe live --pitch 5 --formant 2.5
echo.
pause
