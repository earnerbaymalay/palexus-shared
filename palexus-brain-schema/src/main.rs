//! `palexus-brain`: inspect, initialise and sync the shared palexus-brain config.

use clap::{Parser, Subcommand, ValueEnum};
use palexus_brain_schema::{config::CONFIG_DIR_ENV, sync::SyncManager, BrainConfig};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Parser)]
#[command(
    name = "palexus-brain",
    version,
    about = "palexus-brain config: show, init, check, schema, sync"
)]
struct Cli {
    /// Config directory (overrides $PALEXUS_BRAIN_CONFIG_DIR and the OS default)
    #[arg(long, global = true)]
    config_dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Config file commands
    #[command(subcommand)]
    Config(ConfigCmd),
    /// Print the JSON Schema for the config
    Schema {
        /// Write to a file instead of stdout
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Git-backed sync of the config directory
    #[command(subcommand)]
    Sync(SyncCmd),
}

#[derive(Subcommand)]
enum ConfigCmd {
    /// Show the config directory and which config files exist
    Path,
    /// Print the effective config (defaults + files + env)
    Show {
        #[arg(short, long, value_enum, default_value_t = Format::Toml)]
        format: Format,
    },
    /// Write the default config to config.toml
    Init {
        /// Overwrite an existing config.toml
        #[arg(long)]
        force: bool,
    },
    /// Load the config and report any errors (exit code 1 on failure)
    Check,
}

#[derive(Subcommand)]
enum SyncCmd {
    /// Commit config changes now (and pull/push if a remote is configured)
    Now,
    /// Watch the config directory and auto-commit until Ctrl-C
    Watch,
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Toml,
    Json,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with_target(false)
        .init();

    let cli = Cli::parse();
    if let Some(dir) = &cli.config_dir {
        // Library code resolves the directory through this variable.
        std::env::set_var(CONFIG_DIR_ENV, dir);
    }
    if let Err(e) = run(cli.command).await {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

async fn run(command: Command) -> Result<(), Box<dyn std::error::Error>> {
    let dir = BrainConfig::config_dir()?;
    match command {
        Command::Config(ConfigCmd::Path) => {
            println!("{}", dir.display());
            for name in ["config.toml", "config.yaml", "config.yml", "config.json"] {
                let path = dir.join(name);
                if path.exists() {
                    println!("  found {name}");
                }
            }
        }
        Command::Config(ConfigCmd::Show { format }) => {
            let cfg = BrainConfig::load()?;
            match format {
                Format::Toml => print!("{}", toml::to_string_pretty(&cfg)?),
                Format::Json => println!("{}", serde_json::to_string_pretty(&cfg)?),
            }
        }
        Command::Config(ConfigCmd::Init { force }) => {
            let path = dir.join("config.toml");
            if path.exists() && !force {
                return Err(format!(
                    "{} already exists (use --force to overwrite)",
                    path.display()
                )
                .into());
            }
            let written = BrainConfig::default().save_to(&dir)?;
            println!("wrote {}", written.display());
        }
        Command::Config(ConfigCmd::Check) => {
            let cfg = BrainConfig::load()?;
            println!(
                "ok: {} project(s), model {} at {}",
                cfg.projects.len(),
                cfg.inference.default_model,
                cfg.inference.ollama_url
            );
        }
        Command::Schema { out } => {
            let json = serde_json::to_string_pretty(&BrainConfig::json_schema())?;
            match out {
                Some(path) => {
                    std::fs::write(&path, json)?;
                    println!("wrote {}", path.display());
                }
                None => println!("{json}"),
            }
        }
        Command::Sync(cmd) => {
            let cfg = BrainConfig::load()?;
            if !dir.join(".git").exists() {
                return Err(format!(
                    "{} is not a git repo; run `git init` there to enable sync",
                    dir.display()
                )
                .into());
            }
            let mut manager = SyncManager::new(Arc::new(RwLock::new(cfg)));
            match cmd {
                SyncCmd::Now => {
                    manager.sync_now().await?;
                    println!("sync done");
                }
                SyncCmd::Watch => {
                    manager.start().await?;
                    println!("watching {} (Ctrl-C to stop)", dir.display());
                    tokio::signal::ctrl_c().await?;
                    manager.stop().await;
                }
            }
        }
    }
    Ok(())
}
