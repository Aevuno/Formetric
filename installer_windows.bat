@echo off
setlocal
pushd "%~dp0"
title Formetric - packaging Windows x64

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

cargo packager --version 2>nul | findstr /C:"0.11.8" >nul
if errorlevel 1 (
    echo Installation de cargo-packager 0.11.8...
    cargo install cargo-packager --locked --version 0.11.8 --force
    if errorlevel 1 (
        echo [ERREUR] Installation de cargo-packager impossible.
        goto :failed
    )
)

if exist dist\installer\*.exe del /Q dist\installer\*.exe
pushd crates\formetric
cargo packager --release
set "PACKAGER_RESULT=%errorlevel%"
popd
if not "%PACKAGER_RESULT%"=="0" (
    echo [ERREUR] Construction de l'installateur NSIS echouee.
    goto :failed
)

if not exist dist mkdir dist
set "INSTALLER_COUNT=0"
for %%F in (dist\installer\*.exe) do if exist "%%~fF" (
    set /A INSTALLER_COUNT+=1
    set "INSTALLER_SOURCE=%%~fF"
)
if not "%INSTALLER_COUNT%"=="1" (
    echo [ERREUR] Un seul installateur etait attendu dans dist\installer.
    goto :failed
)
move /Y "%INSTALLER_SOURCE%" dist\Formetric-Setup-x64.exe >nul
if errorlevel 1 (
    echo [ERREUR] Impossible de nommer l'installateur.
    goto :failed
)

cargo run --locked -p xtask -- portable
if errorlevel 1 (
    echo [ERREUR] Construction de la version portable echouee.
    goto :failed
)

cargo run --locked -p xtask -- sums
if errorlevel 1 (
    echo [ERREUR] Calcul des sommes SHA-256 echoue.
    goto :failed
)

if not exist dist\Formetric-Setup-x64.exe goto :failed
if not exist dist\Formetric-Portable-x64.zip goto :failed
if not exist dist\SHA256SUMS.txt goto :failed
echo.
echo Artefacts generes et verifies :
echo   dist\Formetric-Setup-x64.exe
echo   dist\Formetric-Portable-x64.zip
echo   dist\SHA256SUMS.txt
popd
pause
exit /b 0

:failed
set "RESULT=1"
popd
pause
exit /b %RESULT%
