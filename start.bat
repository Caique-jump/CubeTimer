@echo off
setlocal
cd /d "%~dp0"

rem Portable Rust toolchain (D:\Tools\rust) is used when cargo is not on PATH.
if not defined CARGO_HOME if exist "D:\Tools\rust\cargo\bin\cargo.exe" set "CARGO_HOME=D:\Tools\rust\cargo"
if not defined RUSTUP_HOME if exist "D:\Tools\rust\rustup\toolchains" set "RUSTUP_HOME=D:\Tools\rust\rustup"
if exist "D:\Tools\rust\cargo\bin\cargo.exe" set "PATH=D:\Tools\rust\cargo\bin;%PATH%"

set "EXE=%~dp0cube-timer-backend.exe"

if not exist "%EXE%" (
  echo [CubeTimer] cube-timer-backend.exe not found, rebuilding...
  if not exist "frontend\dist\index.html" (
    pushd frontend
    call npm run build
    popd
  )
  cargo build --release --manifest-path backend\Cargo.toml
  if errorlevel 1 (
    echo [CubeTimer] backend build failed.
    pause
    exit /b 1
  )
  copy /Y "backend\target\release\cube-timer-backend.exe" "%EXE%" >nul
)

echo [CubeTimer] launching desktop window app...
start "" "%EXE%"
