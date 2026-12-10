@echo off
REM ====================================================================
REM  RideCircle - one-click install and run (Windows 10/11, 64-bit)
REM
REM  Installs every requirement automatically (idempotent - steps that
REM  are already satisfied are skipped) and then starts the app:
REM
REM    1. Rustup + Rust stable + wasm32 target
REM    2. MSVC Build Tools linker (falls back to the GNU toolchain,
REM       which needs no Visual Studio, if the install is declined)
REM    3. dx CLI (Dioxus 0.7.11) - prebuilt binary, cargo fallback
REM    4. Runs the app
REM
REM  Usage:
REM    install_and_run.bat          dev server with hot reload  (default)
REM    install_and_run.bat prod     production build + run
REM    install_and_run.bat check    install everything, run tests, exit
REM ====================================================================
setlocal EnableExtensions EnableDelayedExpansion
cd /d "%~dp0"
title RideCircle installer / runner

set "CARGO_BIN=%USERPROFILE%\.cargo\bin"
set "PATH=%CARGO_BIN%;%PATH%"
set "DX_VERSION=0.7.11"
set "MODE=%~1"
if "%MODE%"=="" set "MODE=dev"

echo.
echo ============================================================
echo   RideCircle setup  -  mode: %MODE%
echo ============================================================
echo.

REM ---------------------------------------------------------- 1. Rust
where cargo >nul 2>nul
if %errorlevel% equ 0 goto have_cargo

echo [1/4] Rust not found - installing rustup...
where winget >nul 2>nul
if %errorlevel% equ 0 (
    winget install -e --id Rustlang.Rustup --accept-source-agreements --accept-package-agreements
)
where cargo >nul 2>nul
if %errorlevel% equ 0 goto have_cargo

REM Winget missing or failed - direct rustup-init.exe.
echo       downloading rustup-init.exe ...
call :download "https://win.rustup.rs/x86_64" "%TEMP%\rustup-init.exe" || goto fail
"%TEMP%\rustup-init.exe" -y --default-toolchain stable --profile minimal || goto fail
:have_cargo
echo [1/4] Rust OK: cargo on PATH.
for /f "delims=" %%v in ('cargo --version') do echo       %%v

REM ---------------------------------------------------------- 2. linker
echo [2/4] Checking the MSVC linker...
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
set "VSOK="
if exist "%VSWHERE%" (
    for /f "usebackq delims=" %%p in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2^>nul`) do set "VSOK=%%p"
)
if defined VSOK goto have_linker

echo       MSVC Build Tools not found.
echo       This is a one-time download of roughly 2-4 GB and takes
echo       15-40 minutes. Starting the silent install...
where winget >nul 2>nul
if %errorlevel% equ 0 (
    winget install -e --id Microsoft.VisualStudio.2022.BuildTools --accept-source-agreements --accept-package-agreements --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
) else (
    call :download "https://aka.ms/vs/17/release/vs_BuildTools.exe" "%TEMP%\vs_BuildTools.exe" || goto fail
    "%TEMP%\vs_BuildTools.exe" --quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended
)

set "VSOK="
if exist "%VSWHERE%" (
    for /f "usebackq delims=" %%p in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2^>nul`) do set "VSOK=%%p"
)
if defined VSOK goto have_linker

echo.
echo       MSVC is still unavailable - switching Rust to the GNU
echo       toolchain (self-contained linker, no Visual Studio needed).
rustup set default-host x86_64-pc-windows-gnu || goto fail
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal || goto fail
:have_linker
echo [2/4] Linker OK.

REM ---------------------------------------------------------- 3. targets + dx
rustup target add wasm32-unknown-unknown >nul 2>nul
echo [3/4] wasm32-unknown-unknown target OK.

where dx >nul 2>nul
if %errorlevel% equ 0 goto have_dx

echo       dx CLI not found - downloading the prebuilt binary...
call :download "https://github.com/DioxusLabs/dioxus/releases/download/v%DX_VERSION%/dx-x86_64-pc-windows-msvc.zip" "%TEMP%\dx.zip" || goto cargo_dx
mkdir "%TEMP%\dx-extract" 2>nul & rmdir /s /q "%TEMP%\dx-extract" 2>nul & mkdir "%TEMP%\dx-extract"
tar -xf "%TEMP%\dx.zip" -C "%TEMP%\dx-extract" || goto cargo_dx
copy /y "%TEMP%\dx-extract\dx.exe" "%CARGO_BIN%\dx.exe" >nul 2>nul && goto have_dx

:cargo_dx
echo       Prebuilt download failed - compiling dx from source.
echo       (This compiles ~900 crates: 20-40 minutes, needs ~6 GB RAM.)
cargo install dioxus-cli --version %DX_VERSION% --locked || goto fail
:have_dx
echo [3/4] dx OK.
for /f "delims=" %%v in ('dx --version') do echo       %%v

REM ---------------------------------------------------------- 4. run
echo [4/4] All requirements satisfied. Starting...
echo.
if /i "%MODE%"=="check" goto mode_check
if /i "%MODE%"=="prod"  goto mode_prod
goto mode_dev

:mode_dev
echo Dev server with hot reload. First run compiles several minutes.
echo When ready, open  http://localhost:8080
echo The FIRST account you register becomes the platform admin.
echo Press Ctrl+C twice to stop.
echo.
call :ensure_dev_css
dx serve --platform web
goto done

:mode_prod
call scripts\deploy.bat || goto fail
echo.
echo Production server starting on http://localhost:8080
echo Press Ctrl+C twice to stop.
echo.
target\release\ridecircle.exe
goto done

:mode_check
echo Running checks and tests (web + server targets)...
cargo check || goto fail
cargo check --no-default-features --features server || goto fail
cargo test    || goto fail
echo.
echo All checks and tests passed.
goto done

REM ---------------------------------------------------------- helpers

REM Keep a compiled stylesheet at the stable path dx expects if the
REM checked-in one is missing (dx serve regenerates it normally).
:ensure_dev_css
if exist assets\tailwind.css goto :eof
echo (!) assets\tailwind.css missing - dx serve will rebuild it from tailwind.css.
goto :eof

REM :download URL DEST - curl first, PowerShell fallback.
:download
set "URL=%~1"
set "DEST=%~2"
where curl >nul 2>nul
if %errorlevel% equ 0 (
    curl -fSL --retry 3 -o "%DEST%" "%URL%" && exit /b 0
)
powershell -NoProfile -Command "[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -Uri '%URL%' -OutFile '%DEST%'" && exit /b 0
echo       ERROR: could not download %URL%
exit /b 1

:done
echo.
echo ============================================================
echo   RideCircle stopped. Bye!
echo ============================================================
pause
exit /b 0

:fail
echo.
echo ============================================================
echo   SETUP FAILED - read the last error above.
echo   Common fixes:
echo     - network/proxy blocking github.com or win.rustup.rs
echo     - disk space (Rust + MSVC need ~10 GB total)
echo     - re-run this script; finished steps are skipped
echo ============================================================
pause
exit /b 1
