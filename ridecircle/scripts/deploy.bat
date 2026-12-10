@echo off
REM ====================================================================
REM  RideCircle - production build for Windows (mirror of deploy.sh)
REM  Builds the web bundle, deploys it next to the release server
REM  binary, then compiles the release server.
REM ====================================================================
setlocal EnableExtensions
cd /d "%~dp0.."

echo ==^> building web bundle (dx build --web)
set "CARGO_PROFILE_DEV_DEBUG=0"
set "CARGO_PROFILE_SERVER_DEV_DEBUG=0"
set "CARGO_PROFILE_WASM_DEV_DEBUG=0"
dx build --web || exit /b 1

set "OUT=target\dx\ridecircle\debug\web\public"
if not exist "%OUT%" set "OUT=dist"
echo ==^> deploying bundle from %OUT% to target\release\public
if exist target\release\public rmdir /s /q target\release\public
robocopy "%OUT%" "target\release\public" /E /NFL /NDL /NJH /NJS >nul
if errorlevel 8 (
    echo ERROR: robocopy failed (exit code 8 or higher)
    exit /b 1
)

REM Keep the stylesheet at its stable literal path (/assets/tailwind.css).
for /f "delims=" %%f in ('dir /b target\release\public\assets\tailwind-*.css 2^>nul') do (
    copy /y "target\release\public\assets\%%f" "target\release\public\assets\tailwind.css" >nul
)

echo ==^> compiling release server (cargo build --release --features server)
cargo build --release --features server || exit /b 1

echo ==^> done. Start the server with: target\release\ridecircle.exe
exit /b 0
