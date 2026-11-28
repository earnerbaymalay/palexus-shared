# Shared GitHub Actions — Reusable Across Projects

## `build-and-test.yml`
Build the Tauri/Rust workspace and run tests across all crates.

```yaml
name: Build and Test

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]

jobs:
  build:
    runs-on: ubuntu-latest
    strategy:
      matrix:
        include:
          - crate: "tauri-rust-template"
            working-directory: "shared/tauri-rust-template"

    steps:
      - uses: actions/checkout@v4

      - name: Set up Rust
        uses: actions-rust-lang/setup-rust-toolchain@v1
        with:
          toolchain: stable

      - name: Cache Cargo
        uses: actions/cache@v3
        with:
          path: ~/.cargo/registry
          key: cargo-registry-${{ runner.os }}-${{ hashFiles('**/Cargo.lock') }}

      - name: Build
        working-directory: ${{ matrix.working-directory }}
        run: cargo build --release

      - name: Test
        working-directory: ${{ matrix.working-directory }}
        run: cargo test --release
```

## `release.yml`
Create a GitHub Release and publish binaries.

```yaml
name: Release

on:
  push:
    tags: ['v*']

jobs:
  release:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Set up Rust
        uses: actions-rust-lang/setup-rust-toolchain@v1
        with:
          toolchain: stable

      - name: Install cargo-release
        run: cargo install cargo-release

      - name: Build and Release
        working-directory: "shared/tauri-rust-template"
        run: |
          cargo release --no-confirm upload

      - name: Publish to crates.io
        working-directory: "shared/ollama-client"
        run: cargo publish
```

## `obsidian-sync.yml`
Sync Obsidian vault changes to Git.

```yaml
name: Obsidian Sync

on:
  push:
    branches: [main]
  workflow_dispatch:

jobs:
  sync:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install Python
        uses: actions/setup-python@v5
        with:
          python-version: "3.12"

      - name: Install obsidian-sync-deps
        run: pip install obsidian

      - name: Sync Vault
        run: obsidian sync --vault ./obsidian-vault --remote origin main
```

## `profile-deploy.yml`
Deploy GitHub Profile site.

```yaml
name: Deploy Profile

on:
  push:
    main-path: '/index.html'
  workflow_dispatch:

jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install Node
        uses: actions/setup-node@v4
        with:
          node-version: '20'

      - name: Build Static Site
        run: echo "Site already static - no build step"

      - name: Deploy to GitHub Pages
        uses: peaceiris/actions-gh-pages@v3
        with:
          github_token: ${{ secrets.GITHUB_TOKEN }}
          publish_dir: .
          keep-history: false
```

## Usage
Copy these into `.github/workflows/` in any project. They're designed to be matrix-expanded across the 13-project roadmap.