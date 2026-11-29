<#
.SYNOPSIS
    GitHub Self-Hosted Runner Setup for Surface Pro 9 (Windows)

.DESCRIPTION
    Downloads, configures, and registers a GitHub Actions self-hosted runner on Windows.
    Run in an elevated PowerShell session when installing as a Windows service.
#>

param(
    [string]$RepoOwner  = "earnerbaymalay",
    [string]$RepoName   = "ai-cli-work",
    [string]$RunnerName = "surface-pro-9",
    [string]$Labels     = "self-hosted,windows,x64,surface-pro-9",
    [string]$RunnerDir  = "C:\actions-runner",
    [string]$WorkDir    = "_work",
    [switch]$SkipService
)

$ErrorActionPreference = "Stop"

Write-Host "=== GitHub Self-Hosted Runner Setup (Windows) ===" -ForegroundColor Cyan

if (-not (Get-Command gh -ErrorAction SilentlyContinue)) {
    Write-Error "GitHub CLI (gh) not found. Install from https://cli.github.com/"
    exit 1
}

gh auth status *> $null
if ($LASTEXITCODE -ne 0) {
    Write-Error "gh CLI is not authenticated. Run: gh auth login"
    exit 1
}

Write-Host "Requesting runner registration token for $RepoOwner/$RepoName..." -ForegroundColor Yellow
$tokenRaw = gh api -X POST "repos/$RepoOwner/$RepoName/actions/runners/registration-token" --jq ".token"
if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($tokenRaw)) {
    Write-Error "Failed to obtain runner registration token."
    exit 1
}
$runnerToken = $tokenRaw.Trim().Trim('"')

if (-not (Test-Path $RunnerDir)) {
    New-Item -ItemType Directory -Path $RunnerDir -Force | Out-Null
}
Set-Location $RunnerDir

$runnerVersion = "2.321.0"
if (-not (Test-Path (Join-Path $RunnerDir "config.cmd"))) {
    $runnerUrl = "https://github.com/actions/runner/releases/download/v$runnerVersion/actions-runner-win-x64-$runnerVersion.zip"
    Write-Host "Downloading GitHub Actions Runner v$runnerVersion..." -ForegroundColor Yellow
    Invoke-WebRequest -Uri $runnerUrl -OutFile "runner.zip" -UseBasicParsing
    Expand-Archive -Path "runner.zip" -DestinationPath "." -Force
    Remove-Item -Path "runner.zip" -Force -ErrorAction SilentlyContinue
}

Write-Host "Configuring runner '$RunnerName'..." -ForegroundColor Yellow
& .\config.cmd --url "https://github.com/$RepoOwner/$RepoName" `
    --token $runnerToken `
    --name $RunnerName `
    --labels $Labels `
    --work $WorkDir `
    --unattended `
    --replace

if ($LASTEXITCODE -ne 0) {
    Write-Error "Runner configuration failed."
    exit 1
}

if (-not $SkipService) {
    Write-Host "Installing and starting Windows service..." -ForegroundColor Yellow
    & .\svc.cmd install
    & .\svc.cmd start
}

Write-Host "Runner configured in $RunnerDir!" -ForegroundColor Green
