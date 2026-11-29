#!/usr/bin/env bash
# Install GitHub Actions workflows for a project
# Usage: ./install.sh [project-directory]

set -euo pipefail

PROJECT_DIR="${1:-.}"
WORKFLOWS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "Installing GitHub Actions workflows to $PROJECT_DIR"
mkdir -p "$PROJECT_DIR/.github/workflows"

for workflow in build-and-test.yml release.yml deploy-pages.yml obsidian-sync.yml profile-deploy.yml windows-build.yml; do
  if [ -f "$WORKFLOWS_DIR/$workflow" ]; then
    cp "$WORKFLOWS_DIR/$workflow" "$PROJECT_DIR/.github/workflows/$workflow"
    echo "[OK] Installed $workflow"
  fi
done

echo ""
echo "All workflows installed successfully."
