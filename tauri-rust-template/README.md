# Tauri + Rust Workspace Template

Base for the ecosystem's desktop apps: a Tauri 2 window, a Vite + TypeScript frontend, a companion CLI, and a shared library for config, errors, Ed25519 signing and file helpers. Copy it, rename the identity, add your commands.

## Quick start

Prerequisites: Rust (stable), Node.js 20+, and the [Tauri 2 system prerequisites](https://v2.tauri.app/start/prerequisites/) (WebView2 on Windows).

```bash
./build.sh dev        # install frontend deps, run Vite + the app with hot reload
./build.sh build      # production build + installers (target/release/bundle/)
./build.sh test       # cargo test --workspace
```

On Windows use `build.cmd` with the same commands. Run `./build.sh help` for the full list.

## Layout

```
Cargo.toml                 workspace + shared dependency versions
crates/
  app/                     Tauri binary
    tauri.conf.json        window, CSP, bundle config (the Tauri CLI finds it from the root)
    capabilities/          permissions granted to the main window
    icons/
    src/main.rs            plugins, state, command registration
  core/                    #[tauri::command]s and AppState (depends on tauri)
  cli/                     `tauri-cli` companion binary (no tauri dependency)
  shared/                  config, errors, crypto, fs, logging (no tauri dependency)
frontend/                  Vite + TypeScript UI, built to frontend/dist
```

`shared` and `cli` don't depend on Tauri, so they build fast and can be reused by non-GUI tools.

## Commands exposed to the frontend

| Command | Returns |
|---------|---------|
| `greet(name)` | greeting string (IPC smoke test) |
| `get_config()` | current `AppConfig` |
| `set_config(config)` | saves `config.toml`, then updates state |
| `system_info()` | OS, arch, CPU count, app and Tauri versions |

Errors serialize as their message string, so `invoke(...)` rejects with readable text.

To add one: write a `#[tauri::command]` fn in `crates/core/src/commands.rs`, add it to `generate_handler![...]` in `crates/app/src/main.rs`, and call `invoke('name', { args })` from the frontend.

## Plugins

`opener`, `dialog`, `fs`, `store`, each granted its `:default` permission set in `crates/app/capabilities/default.json`. To add a plugin: add the crate to the workspace and `crates/app/Cargo.toml`, register it in `main.rs`, and add its permission to the capability file.

## Configuration

`AppConfig::load()` layers, later wins:

1. defaults (`AppConfig::default()`)
2. `config.{toml,yaml,yml,json}` in the config dir: `$TAURI_APP_CONFIG_DIR`, else `<OS config dir>/tauri-app`
3. env vars `TAURI_APP_<SECTION>__<FIELD>`, e.g. `TAURI_APP_WINDOW__WIDTH=1440` (double underscore nests, so field names keep their `_`)

```toml
[app]
name = "My App"
identifier = "com.mycompany.myapp"

[window]
title = "My App"
width = 1400.0

[logging]
level = "debug"
format = "json"
```

## CLI

```bash
cargo run -p tauri-cli -- config path            # where config lives
cargo run -p tauri-cli -- config show            # effective config (defaults + files + env)
cargo run -p tauri-cli -- config reset           # write defaults to config.toml
cargo run -p tauri-cli -- gen-key -o key         # writes key (private) and key.pub
cargo run -p tauri-cli -- sign -k key file.bin > file.sig
cargo run -p tauri-cli -- verify -k key.pub -s @file.sig file.bin   # exit 0 valid, 1 invalid
```

Keys are raw Ed25519 bytes, base64 in `-----BEGIN PRIVATE KEY-----` / `PUBLIC KEY` blocks; signatures are hex.

## Making it yours

1. `crates/app/tauri.conf.json`: `productName`, `identifier`, window title.
2. `crates/shared/src/config.rs`: defaults in `AppConfig::default()`, the `tauri-app` config dir name, the `TAURI_APP_` env prefix.
3. `crates/app/icons/`: replace `icon.ico`; for macOS/Linux bundles generate a full set with `npx tauri icon path/to/icon.png`.

## License

MIT OR Apache-2.0
