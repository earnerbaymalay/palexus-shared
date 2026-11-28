@echo off
REM Install GitHub Actions workflows for a project on Windows
REM Usage: install.cmd [project-directory]

setlocal enabledelayedexpansion

set PROJECT_DIR=%~1
if "%PROJECT_DIR%"=="" set PROJECT_DIR=.

set WORKFLOWS_DIR=%~dp0

echo 🔧 Installing GitHub Actions workflows to %PROJECT_DIR%

if not exist "%PROJECT_DIR%\.github\workflows" mkdir "%PROJECT_DIR%\.github\workflows"

for %%w in (build-and-test.yml release.yml obsidian-sync.yml profile-deploy.yml) do (
  copy /Y "%WORKFLOWS_DIR%%%w" "%PROJECT_DIR%\.github\workflows\%%w" >nul
  echo ✅ Installed %%w
)

echo.
echo ✅ All workflows installed successfully
echo.
echo Note: You may need to configure repository secrets:
echo   - CARGO_REGISTRY_TOKEN (for crates.io publishing)
echo   - GITHUB_TOKEN (auto-provided)