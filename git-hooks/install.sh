#!/bin/bash
# Install git hooks for a project
# Usage: ./install.sh [project-directory]

set -e

PROJECT_DIR="${1:-.}"
HOOKS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "🔧 Installing git hooks to $PROJECT_DIR"

# Ensure .git/hooks exists
mkdir -p "$PROJECT_DIR/.git/hooks"

# Copy hooks
for hook in pre-commit commit-msg pre-push; do
  cp "$HOOKS_DIR/$hook" "$PROJECT_DIR/.git/hooks/$hook"
  chmod +x "$PROJECT_DIR/.git/hooks/$hook"
  echo "✅ Installed $hook"
done

echo ""
echo "✅ All hooks installed successfully"
echo ""
echo "To uninstall, run: rm $PROJECT_DIR/.git/hooks/pre-commit $PROJECT_DIR/.git/hooks/commit-msg $PROJECT_DIR/.git/hooks/pre-push"