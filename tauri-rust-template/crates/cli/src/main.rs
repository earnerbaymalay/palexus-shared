//! `tauri-cli`: config management and Ed25519 sign/verify for the app.

use clap::{Parser, Subcommand};
use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;
use tauri_shared::config::{AppConfig, CONFIG_DIR_ENV};
use tauri_shared::crypto::{self, KeyPair};
use tauri_shared::error::Result;

#[derive(Parser)]
#[command(name = "tauri-cli", version, about = "Tauri app companion CLI: config and Ed25519 signing")]
struct Cli {
    /// Config directory (overrides $TAURI_APP_CONFIG_DIR and the OS default)
    #[arg(long, global = true)]
    config_dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Manage configuration
    #[command(subcommand)]
    Config(ConfigAction),

    /// Generate an Ed25519 key pair (PEM-like blocks)
    GenKey {
        /// Write the private key here and the public key to <OUTPUT>.pub; default: print both
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Derive the key deterministically from a seed phrase
        #[arg(long)]
        seed: Option<String>,
    },

    /// Sign a file (or stdin); prints the signature as hex
    Sign {
        /// Private key file from `gen-key`
        #[arg(short, long)]
        key: PathBuf,
        /// File to sign; omit to read stdin
        input: Option<PathBuf>,
    },

    /// Verify a signature; exits 0 if valid, 1 if not
    Verify {
        /// Public key file (`<key>.pub` from `gen-key`)
        #[arg(short, long)]
        key: PathBuf,
        /// Signature hex, or @file to read it from a file
        #[arg(short, long)]
        signature: String,
        /// File that was signed
        input: PathBuf,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Print the config directory
    Path,
    /// Print the effective configuration (defaults + files + env)
    Show,
    /// Write the default configuration to config.toml (overwrites)
    Reset,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Some(dir) = &cli.config_dir {
        std::env::set_var(CONFIG_DIR_ENV, dir);
    }
    match run(cli.command) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<ExitCode> {
    match command {
        Command::Config(ConfigAction::Path) => println!("{}", AppConfig::config_dir()?.display()),
        Command::Config(ConfigAction::Show) => print!("{}", toml::to_string_pretty(&AppConfig::load()?)?),
        Command::Config(ConfigAction::Reset) => {
            let path = AppConfig::default().save()?;
            println!("wrote {}", path.display());
        }
        Command::GenKey { output, seed } => {
            let kp = match seed {
                Some(seed) => crypto::key_pair_from_seed_phrase(&seed),
                None => KeyPair::generate(),
            };
            match output {
                Some(path) => {
                    let pub_path = path.with_extension("pub");
                    std::fs::write(&path, kp.signing_key_to_pem())?;
                    std::fs::write(&pub_path, kp.verifying_key_to_pem())?;
                    println!("private key: {}\npublic key:  {}", path.display(), pub_path.display());
                }
                None => print!("{}{}", kp.signing_key_to_pem(), kp.verifying_key_to_pem()),
            }
        }
        Command::Sign { key, input } => {
            let kp = KeyPair::from_pem(&std::fs::read_to_string(key)?)?;
            let data = match input {
                Some(path) => std::fs::read(path)?,
                None => {
                    let mut buf = Vec::new();
                    std::io::stdin().read_to_end(&mut buf)?;
                    buf
                }
            };
            println!("{}", crypto::to_hex(&kp.sign(&data).to_bytes()));
        }
        Command::Verify { key, signature, input } => {
            let vk = crypto::verifying_key_from_pem(&std::fs::read_to_string(key)?)?;
            let sig_hex = match signature.strip_prefix('@') {
                Some(path) => std::fs::read_to_string(path)?,
                None => signature,
            };
            let sig = crypto::signature_from_hex(&sig_hex)?;
            return Ok(match crypto::verify_signature(&vk, &std::fs::read(input)?, &sig) {
                Ok(()) => {
                    println!("valid");
                    ExitCode::SUCCESS
                }
                Err(_) => {
                    println!("INVALID");
                    ExitCode::FAILURE
                }
            });
        }
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::Cli;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }
}
