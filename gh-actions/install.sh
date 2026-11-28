#!/bin/bash
# Install GitHub Actions workflows for a project
# Usage: ./install.sh [project-directory]

set -e

PROJECT_DIR="${1:-.}"
WORKFLOWS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "🔧 Installing GitHub Actions workflows to $PROJECT_DIR"

mkdir -p "$PROJECT_DIR/.github/workflows"

for workflow in build-and-test.yml release.yml obsidian-sync.yml profile-deploy.yml; do
  cp "$WORKFLOWS_DIR/$workflow" "$PROJECT_DIR/.github/workflows/$workflow"
  echo "✅ Installed $workflow"
done

echo ""
echo "✅ All workflows installed successfully"
echo ""
echo "Note: You may need to configure repository secrets:"
echo "  - CARGO_REGISTRY_TOKEN (for crates.io publishing)"
echo "  - GITHUB_TOKEN (auto-provided)"