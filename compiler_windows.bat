@echo off
setlocal
pushd "%~dp0"
title Formetric - compilation

where cargo >nul 2>nul
if errorlevel 1 (
    echo [ERREUR] Rust / Cargo introuvable. Installez-le depuis https://rustup.rs
    goto :failed
)

cargo build --release --locked -p formetric
if errorlevel 1 (
    echo [ERREUR] Compilation de Formetric echouee.
    goto :failed
)

if not exist dist mkdir dist
copy /Y target\release\formetric.exe dist\Formetric.exe >nul
if errorlevel 1 (
    echo [ERREUR] Copie de l'executable vers dist impossible.
    goto :failed
)

echo.
echo Termine : dist\Formetric.exe
popd
pause
exit /b 0

:failed
set "RESULT=1"
popd
pause
exit /b %RESULT%
