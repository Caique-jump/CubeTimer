@echo off
setlocal
tasklist /FI "IMAGENAME eq cube-timer-backend.exe" 2>nul | find /I "cube-timer-backend.exe" >nul
if errorlevel 1 (
  echo [CubeTimer] server is not running.
  exit /b 0
)
taskkill /IM cube-timer-backend.exe /F >nul
echo [CubeTimer] server stopped.
