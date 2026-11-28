//! Application Configuration
//! Handles loading, saving, and managing application configuration from multiple sources.

use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use figment::{Figment, providers::{Env, Format, Json, Serialized, Toml, Yaml}};
use crate::error::Result;

/// Overrides the config directory (default: `<OS config dir>/tauri-app`).
pub const CONFIG_DIR_ENV: &str = "TAURI_APP_CONFIG_DIR";

/// Main application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub app: AppSettings,
    pub window: WindowSettings,
    pub security: SecuritySettings,
    pub updater: UpdaterSettings,
    pub database: DatabaseSettings,
    pub logging: LoggingSettings,
}

/// Application-specific settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub name: String,
    pub version: String,
    pub identifier: String,
    pub global_shortcuts_enabled: bool,
    pub auto_check_updates: bool,
    pub telemetry_enabled: bool,
}

/// Window configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowSettings {
    pub title: String,
    pub width: f64,
    pub height: f64,
    pub min_width: Option<f64>,
    pub min_height: Option<f64>,
    pub max_width: Option<f64>,
    pub max_height: Option<f64>,
    pub resizable: bool,
    pub fullscreen: bool,
    pub maximized: bool,
    pub visible: bool,
    pub transparent: bool,
    pub decorations: bool,
    pub always_on_top: bool,
    pub center: bool,
}

/// Security settings (CSP, permissions, etc.)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecuritySettings {
    pub csp: Option<String>,
    pub dangerous_remote_domains: Vec<String>,
    pub dangerous_local_hosts: Vec<String>,
    pub devtools: bool,
}

/// Updater configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdaterSettings {
    pub active: bool,
    pub endpoints: Vec<String>,
    pub dialog: bool,
    pub pubkey: Option<String>,
}

/// Database configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseSettings {
    pub path: PathBuf,
    pub max_connections: u32,
    pub enable_wal: bool,
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingSettings {
    pub level: String,
    pub format: LogFormat,
    pub file: Option<PathBuf>,
}

/// Log output format
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    Json,
    Pretty,
    Compact,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app: AppSettings {
                name: "Tauri App".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                identifier: "com.example.tauri-app".to_string(),
                global_shortcuts_enabled: true,
                auto_check_updates: true,
                telemetry_enabled: false,
            },
            window: WindowSettings {
                title: "Tauri App".to_string(),
                width: 1200.0,
                height: 800.0,
                min_width: Some(800.0),
                min_height: Some(600.0),
                max_width: None,
                max_height: None,
                resizable: true,
                fullscreen: false,
                maximized: false,
                visible: true,
                transparent: false,
                decorations: true,
                always_on_top: false,
                center: true,
            },
            security: SecuritySettings {
                csp: None,
                dangerous_remote_domains: vec![],
                dangerous_local_hosts: vec![],
                devtools: cfg!(debug_assertions),
            },
            updater: UpdaterSettings {
                active: false,
                endpoints: vec![],
                dialog: true,
                pubkey: None,
            },
            database: DatabaseSettings {
                path: Self::default_db_path(),
                max_connections: 10,
                enable_wal: true,
            },
            logging: LoggingSettings {
                level: "info".to_string(),
                format: LogFormat::Pretty,
                file: None,
            },
        }
    }
}

impl AppConfig {
    /// Get the default database path
    fn default_db_path() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("tauri-app")
            .join("app.db")
    }

    /// Load configuration with precedence (later wins):
    /// 1. built-in defaults
    /// 2. `config.{toml,yaml,yml,json}` in [`AppConfig::config_dir`]
    /// 3. env vars `TAURI_APP_<SECTION>__<FIELD>`, e.g. `TAURI_APP_WINDOW__WIDTH=1440`
    pub fn load() -> Result<Self> {
        Self::load_from(Self::config_dir()?)
    }

    /// Same as [`AppConfig::load`] but reading config files from `dir`.
    pub fn load_from(dir: impl AsRef<Path>) -> Result<Self> {
        let dir = dir.as_ref();
        let config = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::file(dir.join("config.toml")))
            .merge(Yaml::file(dir.join("config.yaml")))
            .merge(Yaml::file(dir.join("config.yml")))
            .merge(Json::file(dir.join("config.json")))
            // `__` nests so field names may contain `_`; skip the dir override itself.
            .merge(Env::prefixed("TAURI_APP_").ignore(&["CONFIG_DIR"]).split("__"))
            .extract()?;
        Ok(config)
    }

    /// Load configuration from a specific file
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let content = std::fs::read_to_string(path)?;

        let config: AppConfig = match path.extension().and_then(|e| e.to_str()) {
            Some("toml") => toml::from_str(&content)?,
            Some("yaml") | Some("yml") => serde_yaml::from_str(&content)?,
            Some("json") => serde_json::from_str(&content)?,
            _ => return Err(crate::error::Error::Config(
                crate::error::ConfigError::InvalidFormat("Unsupported config file format".to_string())
            )),
        };

        Ok(config)
    }

    /// Save to `config.toml` in the config directory; returns the path written.
    pub fn save(&self) -> Result<PathBuf> {
        self.save_to(Self::config_dir()?)
    }

    /// Save to `config.toml` in `dir`; returns the path written.
    pub fn save_to(&self, dir: impl AsRef<Path>) -> Result<PathBuf> {
        let dir = dir.as_ref();
        std::fs::create_dir_all(dir)?;
        let path = dir.join("config.toml");
        std::fs::write(&path, toml::to_string_pretty(self)?)?;
        Ok(path)
    }

    /// Config directory: `$TAURI_APP_CONFIG_DIR`, else `<OS config dir>/tauri-app`.
    pub fn config_dir() -> Result<PathBuf> {
        if let Some(dir) = std::env::var_os(CONFIG_DIR_ENV).filter(|d| !d.is_empty()) {
            return Ok(PathBuf::from(dir));
        }
        Ok(dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("tauri-app"))
    }

    /// Get the data directory
    pub fn data_dir() -> Result<PathBuf> {
        Ok(dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("tauri-app"))
    }

    /// Get the cache directory
    pub fn cache_dir() -> Result<PathBuf> {
        Ok(dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("tauri-app"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert_eq!(config.app.name, "Tauri App");
        assert_eq!(config.window.width, 1200.0);
    }

    #[test]
    fn file_then_env_layering_and_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("config.toml"), "[window]
title = \"From file\"
width = 900.0
").unwrap();
        figment::Jail::expect_with(|jail| {
            let cfg = AppConfig::load_from(dir.path()).unwrap();
            assert_eq!(cfg.window.title, "From file");
            assert_eq!(cfg.window.height, 800.0, "unset fields keep defaults");

            jail.set_env("TAURI_APP_WINDOW__MIN_WIDTH", "640");
            let cfg = AppConfig::load_from(dir.path()).unwrap();
            assert_eq!(cfg.window.min_width, Some(640.0));
            assert_eq!(cfg.window.width, 900.0);

            let saved = cfg.save_to(dir.path()).unwrap();
            assert_eq!(AppConfig::load_from_file(saved).unwrap().window.min_width, Some(640.0));
            Ok(())
        });
    }

    #[test]
    fn test_config_dir() {
        let dir = AppConfig::config_dir().unwrap();
        assert!(dir.ends_with("tauri-app"));
    }
}