#!/usr/bin/env bash
# runner-setup.sh — run this on the Surface Pro 9 (Windows) via Git Bash or WSL
# Prerequisites: GitHub CLI (gh) authenticated, or personal access token with 'repo' scope

set -euo pipefail

echo "=== GitHub Self-Hosted Runner Setup (Windows) ==="
echo "This script must be run on the Surface Pro 9 (Windows) in Git Bash or PowerShell."

# Configuration
REPO_OWNER="earnerbaymalay"
REPO_NAME="ai-cli-work"  # or promptpack-marketplace, etc.
RUNNER_NAME="surface-pro-9"
RUNNER_LABELS="self-hosted,windows,x64,surface-pro-9"
WORK_DIR="_work"

# Check for gh CLI
if ! command -v gh &> /dev/null; then
    echo "ERROR: GitHub CLI (gh) not found. Install from https://cli.github.com/"
    exit 1
fi

# Check authentication
if ! gh auth status &> /dev/null; then
    echo "ERROR: gh not authenticated. Run: gh auth login"
    exit 1
fi

echo "Getting runner registration token..."
RUNNER_TOKEN=$(gh api -X POST "repos/${REPO_OWNER}/${REPO_NAME}/actions/runners/registration-token" --jq '.token')

if [[ -z "$RUNNER_TOKEN" ]]; then
    echo "Failed to get registration token."
    exit 1
fi

# Create runner directory
mkdir -p "$HOME/actions-runner"
cd "$HOME/actions-runner"

# Download runner
RUNNER_VERSION="2.317.0"
RUNNER_URL="https://github.com/actions/runner/releases/download/v${RUNNER_VERSION}/actions-runner-win-x64-${RUNNER_VERSION}.zip"
echo "Downloading runner v${RUNNER_VERSION}..."
curl -L -o runner.zip "$RUNNER_URL"
unzip -o runner.zip

# Configure runner
echo "Configuring runner..."
./config.cmd --url "https://github.com/${REPO_OWNER}/${REPO_NAME}" \
    --token "${RUNNER_TOKEN}" \
    --name "${RUNNER_NAME}" \
    --labels "${RUNNER_LABELS}" \
    --work "${WORK_DIR}" \
    --unattended \
    --replace

# Install as service
echo "Installing as Windows service..."
./svc.cmd install
./svc.cmd start

echo "Runner installed and started as service!"
echo "Check status: ./svc.cmd status"
echo "View logs: Event Viewer -> Applications and Services Logs -> GitHub Actions Runner"