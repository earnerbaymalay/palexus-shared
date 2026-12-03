# palexus-shared

Shared foundation Rust crates, project templates, GitHub Actions workflows, and Git hooks for the local-first Palexus ecosystem.

## Prerequisites

| Tool | Version | Needed for |
| --- | --- | --- |
| Rust (cargo) | 1.75+ | building the crates |
| Git | any | clone / dependencies |

Run `node scripts/prereqs.mjs` for a guided check: it reports what is missing, shows the exact install command for your OS and asks before running it (`--check` report-only, `--yes` accept all). No sibling repositories or specific folder layout are required.

## Workspace Crates & Modules

| Path | Kind | Description |
|------|------|-------------|
| [`ollama-client`](ollama-client/) | Rust crate (`ollama-client`) | Async client for a local Ollama server (`version`, `list_models`, `generate`, `chat`, `embed`, timing metrics) |
| [`palexus-brain-schema`](palexus-brain-schema/) | Rust crate + CLI (`palexus-brain`) | Typed configuration schema, layered loading (`figment`), JSON Schema validation, and git-backed sync |
| [`tauri-rust-template`](tauri-rust-template/) | Standalone template workspace | Tauri 2 + Vite/TypeScript + Rust (`app`, `core`, `cli`, `shared`) starter template (excluded from root Cargo workspace so it remains self-contained) |
| [`gh-actions`](gh-actions/) | CI/CD templates | Reusable GitHub Actions workflows and self-hosted runner setup scripts |
| [`git-hooks`](git-hooks/) | Git hook scripts | Cross-platform `pre-commit`, `commit-msg` (Conventional Commits), and `pre-push` hooks |

## Usage & Semver Pinning

Downstream repositories should pin a tagged release rather than tracking `master` directly so upstream changes do not break downstream builds unexpectedly.

In your downstream `Cargo.toml`:

```toml
[dependencies]
ollama-client = { git = "https://github.com/earnerbaymalay/palexus-shared.git", tag = "v0.1.0", package = "ollama-client" }
palexus-brain-schema = { git = "https://github.com/earnerbaymalay/palexus-shared.git", tag = "v0.1.0", package = "palexus-brain-schema" }
```

> **Note:** `tag = "v0.1.0"` is the baseline release pin for downstream consumers such as `promptpack-marketplace`.

### Quick Start (`ollama-client`)

```rust
use ollama_client::{ChatRequest, Client, Message};

#[tokio::main]
async fn main() -> Result<(), ollama_client::Error> {
    let client = Client::from_env();
    let resp = client
        .chat(&ChatRequest::new("qwen3.5:2b", vec![Message::user("Hello")]))
        .await?;
    println!("{}", resp.message.content);
    Ok(())
}
```

### Quick Start (`palexus-brain-schema`)

```rust
use palexus_brain_schema::{schema, BrainConfig};

let cfg = BrainConfig::load()?;
println!("{} via {}", cfg.inference.default_model, cfg.inference.ollama_url);
let _schema = schema::brain_config_schema();
```

## Development

Verify the entire workspace from the repository root:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## License

Licensed under the [Apache License 2.0](LICENSE). You may use, modify and redistribute this project, including commercially, provided you keep the copyright notice and the [NOTICE](NOTICE) file, credit the original project and author (earnerbaymalay), and state any changes you made. The name "Palexus Shared" and related branding are not licensed for use as the name of a derivative product.

If you build on Palexus Shared, please link to https://github.com/earnerbaymalay/palexus-shared in your README or credits screen.

