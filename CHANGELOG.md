# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-04

### Added
- `ollama-client` (`0.1.0`): Async Rust client for a local Ollama server supporting `version`, `list_models`, `generate`, `chat`, `embed`, and timing metrics.
- `palexus-brain-schema` (`0.1.0`): Typed configuration schema, layered config loading (`figment`), JSON Schema validation (`schemars` / `jsonschema`), git-backed sync, and `palexus-brain` CLI.
- `tauri-rust-template` (`0.1.0`): Standalone Tauri 2 + Vite/TypeScript + Rust (`app`, `core`, `cli`, `shared`) starter template workspace (excluded from root Cargo workspace).
- `gh-actions`: Reusable GitHub Actions workflows (`build-and-test`, `release`, `windows-build`, `deploy-pages`, `obsidian-sync`, `profile-deploy`) and self-hosted runner setup scripts (`runner-setup.sh`, `runner-setup.ps1`).
- `git-hooks`: Cross-platform `pre-commit`, `commit-msg` (Conventional Commits), and `pre-push` hook scripts with install helpers.
- Root Cargo workspace (`Cargo.toml`), `README.md` with semver release pinning guidance, `.github/CODEOWNERS`, and guided prerequisites checker (`scripts/prereqs.mjs`).
- CI workflow (`.github/workflows/ci.yml`) enforcing `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.

### Changed
- Relicense repository and crates under Apache License 2.0 (`LICENSE`) with `NOTICE` attribution and branding terms.

### Security
- CI secret-scanning gate via `gitleaks/gitleaks-action` in `.github/workflows/ci.yml`.
