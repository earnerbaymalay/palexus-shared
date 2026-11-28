# palexus-brain-schema

Shared configuration for palexus-brain: typed config, layered loading, JSON Schema, and git-backed sync of the config directory. Library plus a `palexus-brain` CLI.

## CLI

```bash
cargo run -- config path                 # config dir and which config files exist
cargo run -- config init                 # write defaults to config.toml (--force to overwrite)
cargo run -- config show [-f json]       # effective config: defaults + files + env
cargo run -- config check                # load and report errors (exit 1 on failure)
cargo run -- schema [-o brain.schema.json]
cargo run -- sync now                    # commit config changes (pull/push if a remote is set)
cargo run -- sync watch                  # auto-commit on change until Ctrl-C
```

`--config-dir <DIR>` works with any command. Sync needs the config dir to be a git repo (`git init` there once).

## Config layering

`BrainConfig::load()` merges, later wins:

1. built-in defaults (`BrainConfig::default()`)
2. `config.{toml,yaml,yml,json}` in the config dir: `$PALEXUS_BRAIN_CONFIG_DIR`, else `<OS config dir>/palexus-brain`
3. env vars `PALEXUS_BRAIN_<SECTION>__<FIELD>`, e.g. `PALEXUS_BRAIN_INFERENCE__DEFAULT_MODEL=qwen3.5:2b`

Sections: `brain`, `sync`, `storage`, `inference`, `projects`.

## Library

```rust
use palexus_brain_schema::{BrainConfig, schema};

let cfg = BrainConfig::load()?;
println!("{} via {}", cfg.inference.default_model, cfg.inference.ollama_url);

// Validate arbitrary JSON against the config schema
let errors = schema::validate_json(&schema::brain_config_schema(), &value)?;
```

## License

MIT OR Apache-2.0
