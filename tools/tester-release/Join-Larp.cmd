@echo off
powershell.exe -NoProfile -File "%~dp0Join-Larp.ps1"
if errorlevel 1 pause
