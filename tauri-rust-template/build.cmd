@echo off
REM Build script for the Tauri + Rust workspace template (Windows)

setlocal enabledelayedexpansion

REM Colors
set RED=
set GREEN=
set YELLOW=
set BLUE=
set NC=

REM Check if we're in a terminal that supports colors
for /f "tokens=*" %%a in ('echo prompt $E ^| cmd') do set "ESC=%%a"
set "RED=%ESC%[0;31m"
set "GREEN=%ESC%[0;32m"
set "YELLOW=%ESC%[1;33m"
set "BLUE=%ESC%[0;34m"
set "NC=%ESC%[0m"

REM Configuration
set "WORKSPACE_ROOT=%~dp0"
set "FRONTEND_DIR=%WORKSPACE_ROOT%frontend"

REM Functions
:log_info
echo %BLUE%[INFO]%NC% %~1
goto :eof

:log_success
echo %GREEN%[SUCCESS]%NC% %~1
goto :eof

:log_warning
echo %YELLOW%[WARNING]%NC% %~1
goto :eof

:log_error
echo %RED%[ERROR]%NC% %~1
goto :eof

:check_prerequisites
call :log_info Checking prerequisites...

where cargo >nul 2>nul
if %errorlevel% neq 0 (
    call :log_error Rust/Cargo not found. Please install Rust: https://rustup.rs/
    exit /b 1
)

where node >nul 2>nul
if %errorlevel% neq 0 (
    call :log_error Node.js not found. Please install Node.js: https://nodejs.org/
    exit /b 1
)

where npm >nul 2>nul
if %errorlevel% neq 0 (
    call :log_error npm not found. Please install npm.
    exit /b 1
)

call :log_success Prerequisites check passed
goto :eof

:install_frontend_deps
call :log_info Installing frontend dependencies...
cd /d "%FRONTEND_DIR%"
npm ci
if %errorlevel% neq 0 (
    call :log_error Failed to install frontend dependencies
    exit /b 1
)
call :log_success Frontend dependencies installed
goto :eof

:build_frontend
call :log_info Building frontend...
cd /d "%FRONTEND_DIR%"
npm run build
if %errorlevel% neq 0 (
    call :log_error Failed to build frontend
    exit /b 1
)
call :log_success Frontend built successfully
goto :eof

:build_rust
set "RELEASE_FLAG=%~1"
call :log_info Building Rust workspace (release: %RELEASE_FLAG%)...
cd /d "%WORKSPACE_ROOT%"

if "%RELEASE_FLAG%"=="true" (
    cargo build --release --workspace
) else (
    cargo build --workspace
)

if %errorlevel% neq 0 (
    call :log_error Failed to build Rust workspace
    exit /b 1
)
call :log_success Rust workspace built successfully
goto :eof

:run_dev
call :log_info Starting Tauri development server...
rem Run from the root: the Tauri CLI finds crates\app\tauri.conf.json itself.
cd /d "%WORKSPACE_ROOT%"
call "%FRONTEND_DIR%\node_modules\.bin\tauri.cmd" dev
goto :eof

:build_tauri
set "TARGET=%~1"
call :log_info Building Tauri application...
cd /d "%WORKSPACE_ROOT%"

if "%TARGET%"=="" (
    call "%FRONTEND_DIR%\node_modules\.bin\tauri.cmd" build
) else (
    call "%FRONTEND_DIR%\node_modules\.bin\tauri.cmd" build --target "%TARGET%"
)

if %errorlevel% neq 0 (
    call :log_error Failed to build Tauri application
    exit /b 1
)
call :log_success Tauri application built successfully
goto :eof

:run_tests
call :log_info Running tests...
cd /d "%WORKSPACE_ROOT%"
cargo test --workspace
if %errorlevel% neq 0 (
    call :log_error Tests failed
    exit /b 1
)

cd /d "%FRONTEND_DIR%"
REM Add frontend tests here when available
REM npm test

call :log_success Tests passed
goto :eof

:clean
call :log_info Cleaning build artifacts...
cd /d "%WORKSPACE_ROOT%"
cargo clean
if %errorlevel% neq 0 (
    call :log_warning cargo clean failed
)

cd /d "%FRONTEND_DIR%"
if exist dist rmdir /s /q dist
if exist node_modules\.vite rmdir /s /q node_modules\.vite

call :log_success Clean completed
goto :eof

:format_code
call :log_info Formatting code...
cd /d "%WORKSPACE_ROOT%"
cargo fmt --all
if %errorlevel% neq 0 (
    call :log_warning cargo fmt failed
)

cd /d "%FRONTEND_DIR%"
npx prettier --write . 2>nul || call :log_warning Prettier not available, skipping frontend formatting

call :log_success Code formatted
goto :eof

:lint_code
call :log_info Linting code...
cd /d "%WORKSPACE_ROOT%"
cargo clippy --workspace -- -D warnings
if %errorlevel% neq 0 (
    call :log_error Clippy found issues
    exit /b 1
)

cd /d "%FRONTEND_DIR%"
npx eslint . 2>nul || call :log_warning ESLint not available, skipping frontend linting

call :log_success Linting passed
goto :eof

:usage
echo Usage: %~nx0 ^<command^> [options]
echo.
echo Commands:
echo     dev                 Run Tauri app in development mode
echo     build [target]      Build Tauri app for production (optional target)
echo     build-rust [release] Build Rust workspace (release: true/false, default: false)
echo     build-frontend      Build frontend only
echo     install-deps        Install frontend dependencies
echo     test                Run all tests
echo     clean               Clean build artifacts
echo     format              Format code
echo     lint                Lint code
echo     help                Show this help message
echo.
echo Examples:
echo     %~nx0 dev
echo     %~nx0 build
echo     %~nx0 build x86_64-pc-windows-msvc
echo     %~nx0 build-rust true
echo     %~nx0 test
goto :eof

REM Main
set "COMMAND=%~1"
if "%COMMAND%""=="" set "COMMAND=help"

if "%COMMAND%"=="dev" (
    call :check_prerequisites
    call :install_frontend_deps
    call :run_dev
) else if "%COMMAND%"=="build" (
    call :check_prerequisites
    call :install_frontend_deps
    call :build_frontend
    call :build_tauri "%~2"
) else if "%COMMAND%"=="build-rust" (
    call :check_prerequisites
    call :build_rust "%~2"
) else if "%COMMAND%"=="build-frontend" (
    call :check_prerequisites
    call :install_frontend_deps
    call :build_frontend
) else if "%COMMAND%"=="install-deps" (
    call :check_prerequisites
    call :install_frontend_deps
) else if "%COMMAND%"=="test" (
    call :check_prerequisites
    call :run_tests
) else if "%COMMAND%"=="clean" (
    call :clean
) else if "%COMMAND%"=="format" (
    call :format_code
) else if "%COMMAND%"=="lint" (
    call :lint_code
) else if "%COMMAND%"=="help" (
    call :usage
) else (
    call :log_error Unknown command: %COMMAND%
    call :usage
    exit /b 1
)