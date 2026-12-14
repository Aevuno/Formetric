@echo off
setlocal
pushd "%~dp0"
title Formetric - compilation
where cargo >nul 2>nul
if errorlevel 1 (
  echo [ERREUR] Rust / Cargo introuvable. Installez-le depuis https://rustup.rs
  pause
  exit /b 1
)
cargo build --release -p formetric
if errorlevel 1 (
  echo Compilation echouee.
  pause
  exit /b 1
)
if not exist dist mkdir dist
copy /Y target\release\formetric.exe dist\Formetric.exe >nul
echo.
echo Termine : dist\Formetric.exe
pause
endlocal
