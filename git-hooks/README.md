# Git Hooks — Shared Across Projects

## pre-commit
Run clippy, check fmt, check for common mistakes.

```bash
#!/bin/bash
set -e

# Run cargo clippy on changed crates
changed=$(git diff --name-only --cached | grep -E '^shared/|^crates/' || true)
if [ -n "$changed" ]; then
  cargo clippy --all-targets --workspace -- $changed 2>&1 | tail -20
fi

# Check formatting
cargo fmt --check 2>&1 | tail -5

# Check for TODO/FIXME in new code
if git diff --cached --stat | grep -q 'new'; then
  git diff --cached -p | grep -i -E '(todo|fixme)' && echo '⚠️  TODO/FIXME found in staged changes'
fi
```

## commit-msg
Enforce commit message convention.

```bash
#!/bin/bash
set -e
msg=$(cat $1)
if ! echo "$msg" | grep -qE '^(feat|fix|docs|style|refactor|perf|test|chore|build|ci|refactor|fix): .{1,100}$'; then
  echo '⚠️  Commit message does not match conventional format'
  echo 'Expected: <type>: <description>'
  exit 1
fi
```

## pre-push
Run tests and check for regressions.

```bash
#!/bin/bash
set -e
echo '🧪 Running test suite...'
cargo test 2>&1 | tail -20
```

## Usage
Copy hooks into .git/hooks/ or use via git template:

```bash
git config --global init.templateDir ~/.git-templates
```