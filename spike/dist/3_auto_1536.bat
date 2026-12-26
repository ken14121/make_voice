@echo off
chcp 65001 >nul
cd /d "%~dp0"
voxloom-spike.exe auto --label 1536
echo.
pause
