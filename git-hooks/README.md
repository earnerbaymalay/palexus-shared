# Shared Git Hooks

![Active](https://img.shields.io/badge/Active-569cd6?style=flat-square)
![Nocta](https://img.shields.io/badge/CyberSecure-Nocta-d4a843?style=flat-square)

Reusable, cross-platform (`bash` + Windows CRLF-safe) Git hooks shared across all Rust workspaces, Tauri apps, and static GitHub Pages repositories.

## Hooks

| Hook | Behavior |
|------|----------|
| `pre-commit` | Runs `cargo fmt --check` and `cargo clippy -- -D warnings` when `Cargo.toml` (or nested `src-tauri/Cargo.toml`) and staged `.rs` files exist; validates `firmware_database.json` when staged; warns on new `TODO`/`FIXME` lines |
| `commit-msg` | Enforces Conventional Commits (`feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `chore`, `build`, `ci`, `revert`) with max 100-char subject, stripping `\r` on Windows |
| `pre-push` | Runs `cargo test` for Rust/Tauri repos and schema/test-vector checks (`validate-db.py`, `test-verifier.mjs`) for static repos |

## Installation

```bash
# Linux / macOS / Git Bash
./shared/git-hooks/install.sh ./hwcert

# Windows CMD / PowerShell
.\shared\git-hooks\install.cmd .\hwcert
```
