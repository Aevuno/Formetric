@echo off
setlocal
pushd "%~dp0"
title Formetric - lancement
where cargo >nul 2>nul
if errorlevel 1 (
  echo [ERREUR] Rust / Cargo introuvable.
  echo Installez Rust depuis https://rustup.rs puis relancez ce script.
  pause
  exit /b 1
)
echo Compilation et lancement de Formetric (mode release)...
echo La premiere compilation peut prendre quelques minutes.
cargo run --release -p formetric
if errorlevel 1 (
  echo.
  echo La compilation ou l'execution a echoue. Consultez le message ci-dessus.
  pause
)
endlocal
