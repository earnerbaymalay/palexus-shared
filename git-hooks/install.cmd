@echo off
REM Install git hooks for a project on Windows
REM Usage: install.cmd [project-directory]

setlocal enabledelayedexpansion

set PROJECT_DIR=%~1
if "%PROJECT_DIR%"=="" set PROJECT_DIR=.

set HOOKS_DIR=%~dp0

echo 🔧 Installing git hooks to %PROJECT_DIR%

if not exist "%PROJECT_DIR%\.git\hooks" mkdir "%PROJECT_DIR%\.git\hooks"

for %%h in (pre-commit commit-msg pre-push) do (
  copy /Y "%HOOKS_DIR%%%h" "%PROJECT_DIR%\.git\hooks\%%h" >nul
  echo ✅ Installed %%h
)

echo.
echo ✅ All hooks installed successfully
echo.
echo To uninstall, run: del %PROJECT_DIR%\.git\hooks\pre-commit %PROJECT_DIR%\.git\hooks\commit-msg %PROJECT_DIR%\.git\hooks\pre-push