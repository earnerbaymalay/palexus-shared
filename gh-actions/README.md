# Shared GitHub Actions

![Active](https://img.shields.io/badge/Active-569cd6?style=flat-square)
![Nocta](https://img.shields.io/badge/CyberSecure-Nocta-d4a843?style=flat-square)

Reusable CI/CD workflows and self-hosted runner setup scripts shared across the 13-project local-first ecosystem.

## Included Workflows & Scripts

| File | Purpose |
|------|---------|
| `build-and-test.yml` | Matrix Rust workspace build, test, `rustfmt`, and `clippy -D warnings` |
| `release.yml` | Tag-driven (`v*`) `cargo-release` and `crates.io` publish pipeline |
| `deploy-pages.yml` | Official `actions/deploy-pages@v4` static GitHub Pages pipeline |
| `profile-deploy.yml` | Zero-build static Pages deployment for `earnerbaymalay.github.io` |
| `obsidian-sync.yml` | Automated `obsidian-export` backup sync on `main` |
| `windows-build.yml` | Windows / Surface Pro 9 self-hosted Tauri + Rust + npm build pipeline |
| `runner-setup.ps1` / `.sh` | Automated GitHub Actions self-hosted runner registration for Windows / WSL |
| `install.cmd` / `install.sh` | Copies workflows into `<project>/.github/workflows/` |

## Usage

```bash
# Install workflows into a target repository
./shared/gh-actions/install.sh ./hwcert

# Register local Windows self-hosted runner
pwsh -ExecutionPolicy Bypass -File ./shared/gh-actions/runner-setup.ps1 -RepoName ai-cli-work
```
