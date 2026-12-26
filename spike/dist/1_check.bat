@echo off
chcp 65001 >nul
cd /d "%~dp0"
voxloom-spike.exe devices
echo.
pause
