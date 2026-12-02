//! Configuration types and loading logic for palexus-brain

use crate::error::{ConfigError, Result};
use figment::{
    providers::{Env, Format, Json, Serialized, Toml, Yaml},
    Figment,
};
use schemars::{schema_for, JsonSchema};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Overrides the config directory (default: `<OS config dir>/palexus-brain`).
pub const CONFIG_DIR_ENV: &str = "PALEXUS_BRAIN_CONFIG_DIR";

/// Main palexus-brain configuration
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct BrainConfig {
    #[serde(default)]
    pub brain: BrainSettings,
    #[serde(default)]
    pub sync: SyncSettings,
    #[serde(default)]
    pub storage: StorageSettings,
    #[serde(default)]
    pub inference: InferenceSettings,
    #[serde(default)]
    pub projects: HashMap<String, ProjectConfig>,
}

/// Brain-specific settings
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct BrainSettings {
    pub name: String,
    pub version: String,
    pub data_dir: PathBuf,
    pub config_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub log_level: String,
    pub auto_sync: bool,
    pub sync_interval_secs: u64,
}

impl Default for BrainSettings {
    fn default() -> Self {
        Self {
            name: "palexus-brain".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            data_dir: Self::default_data_dir(),
            config_dir: Self::default_config_dir(),
            cache_dir: Self::default_cache_dir(),
            log_level: "info".to_string(),
            auto_sync: true,
            sync_interval_secs: 300,
        }
    }
}

impl BrainSettings {
    fn default_data_dir() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("palexus-brain")
    }

    fn default_config_dir() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("palexus-brain")
    }

    fn default_cache_dir() -> PathBuf {
        dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("palexus-brain")
    }
}

/// Synchronization settings
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SyncSettings {
    pub enabled: bool,
    pub remote_url: Option<String>,
    pub branch: String,
    pub commit_message_template: String,
    pub auto_commit: bool,
    pub auto_push: bool,
    pub conflict_strategy: ConflictStrategy,
    pub ignored_patterns: Vec<String>,
}

impl Default for SyncSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            remote_url: None,
            branch: "main".to_string(),
            commit_message_template: "palexus-brain: sync config - {timestamp}".to_string(),
            auto_commit: true,
            auto_push: false,
            conflict_strategy: ConflictStrategy::LocalWins,
            ignored_patterns: vec!["*.tmp".to_string(), ".DS_Store".to_string()],
        }
    }
}

/// Conflict resolution strategy
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConflictStrategy {
    LocalWins,
    RemoteWins,
    Merge,
    Manual,
}

/// Storage settings
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct StorageSettings {
    pub backend: StorageBackend,
    pub path: PathBuf,
    pub encryption: EncryptionSettings,
    pub compression: bool,
    pub max_size_mb: u64,
}

impl Default for StorageSettings {
    fn default() -> Self {
        Self {
            backend: StorageBackend::Sqlite,
            path: BrainSettings::default_data_dir().join("brain.db"),
            encryption: EncryptionSettings::default(),
            compression: true,
            max_size_mb: 1024,
        }
    }
}

/// Storage backend type
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StorageBackend {
    Sqlite,
    Libsql,
    Sled,
    FileSystem,
}

/// Encryption settings
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct EncryptionSettings {
    pub enabled: bool,
    pub algorithm: String,
    pub key_derivation: String,
    pub key_file: Option<PathBuf>,
}

impl Default for EncryptionSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            algorithm: "aes-256-gcm".to_string(),
            key_derivation: "argon2id".to_string(),
            key_file: None,
        }
    }
}

/// Inference settings
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct InferenceSettings {
    pub default_model: String,
    pub ollama_url: String,
    pub llama_cpp_path: Option<PathBuf>,
    pub model_cache_dir: PathBuf,
    pub max_parallel: usize,
    pub default_temperature: f32,
    pub default_top_p: f32,
    pub context_window: usize,
}

impl Default for InferenceSettings {
    fn default() -> Self {
        Self {
            default_model: "qwen2.5-coder:1.5b".to_string(),
            ollama_url: "http://localhost:11434".to_string(),
            llama_cpp_path: None,
            model_cache_dir: BrainSettings::default_cache_dir().join("models"),
            max_parallel: 2,
            default_temperature: 0.1,
            default_top_p: 0.9,
            context_window: 8192,
        }
    }
}

/// Per-project configuration
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ProjectConfig {
    pub name: String,
    pub path: PathBuf,
    pub config_overrides: HashMap<String, serde_json::Value>,
    pub sync_enabled: bool,
    pub inference_overrides: Option<InferenceSettings>,
}

impl BrainConfig {
    /// Load configuration with precedence (later wins):
    /// 1. built-in defaults
    /// 2. `config.{toml,yaml,yml,json}` in [`BrainConfig::config_dir`]
    /// 3. environment variables `PALEXUS_BRAIN_<SECTION>__<FIELD>`,
    ///    e.g. `PALEXUS_BRAIN_INFERENCE__DEFAULT_MODEL=qwen3.5:2b`
    pub fn load() -> Result<Self> {
        Self::load_from(Self::config_dir()?)
    }

    /// Same as [`BrainConfig::load`] but reading config files from `config_dir`.
    pub fn load_from(config_dir: impl AsRef<Path>) -> Result<Self> {
        let dir = config_dir.as_ref();
        let mut figment = Figment::from(Serialized::defaults(BrainConfig::default()))
            .merge(Toml::file(dir.join("config.toml")))
            .merge(Yaml::file(dir.join("config.yaml")))
            .merge(Yaml::file(dir.join("config.yml")))
            .merge(Json::file(dir.join("config.json")));
        // `__` separates nesting so field names may contain `_`.
        // Skip the directory override itself, which is not a config field.
        figment = figment.merge(
            Env::prefixed("PALEXUS_BRAIN_")
                .ignore(&["CONFIG_DIR"])
                .split("__"),
        );
        Ok(figment.extract()?)
    }

    /// Load configuration from a specific file
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let content = std::fs::read_to_string(path)?;

        let config: BrainConfig = match path.extension().and_then(|e| e.to_str()) {
            Some("toml") => toml::from_str(&content)?,
            Some("yaml") | Some("yml") => serde_yaml::from_str(&content)?,
            Some("json") => serde_json::from_str(&content)?,
            _ => {
                return Err(ConfigError::InvalidFormat(
                    "Unsupported config file format".to_string(),
                )
                .into())
            }
        };

        Ok(config)
    }

    /// Save configuration to `config.toml` in the config directory; returns the path.
    pub fn save(&self) -> Result<PathBuf> {
        self.save_to(Self::config_dir()?)
    }

    /// Save configuration to `config.toml` in `config_dir`; returns the path.
    pub fn save_to(&self, config_dir: impl AsRef<Path>) -> Result<PathBuf> {
        let config_dir = config_dir.as_ref();
        std::fs::create_dir_all(config_dir)?;
        let config_file = config_dir.join("config.toml");
        std::fs::write(&config_file, toml::to_string_pretty(self)?)?;
        Ok(config_file)
    }

    /// Configuration directory: `$PALEXUS_BRAIN_CONFIG_DIR`, else `<OS config dir>/palexus-brain`.
    pub fn config_dir() -> Result<PathBuf> {
        if let Some(dir) = std::env::var_os(CONFIG_DIR_ENV).filter(|d| !d.is_empty()) {
            return Ok(PathBuf::from(dir));
        }
        Ok(dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("palexus-brain"))
    }

    /// Get the data directory
    pub fn data_dir() -> Result<PathBuf> {
        Ok(dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("palexus-brain"))
    }

    /// Get the cache directory
    pub fn cache_dir() -> Result<PathBuf> {
        Ok(dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("palexus-brain"))
    }

    /// Generate JSON Schema for the configuration
    pub fn json_schema() -> schemars::schema::RootSchema {
        schema_for!(BrainConfig)
    }

    /// Write JSON Schema to file
    pub fn write_json_schema(path: impl AsRef<Path>) -> Result<()> {
        let schema = Self::json_schema();
        let json = serde_json::to_string_pretty(&schema)?;
        std::fs::write(path, json)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = BrainConfig::default();
        assert_eq!(config.brain.name, "palexus-brain");
        assert_eq!(config.inference.default_model, "qwen2.5-coder:1.5b");
    }

    #[test]
    fn test_json_schema_generation() {
        let schema = BrainConfig::json_schema();
        assert!(schema
            .schema
            .metadata
            .as_ref()
            .and_then(|m| m.title.as_ref())
            .is_some());
    }

    #[test]
    // figment::Jail::expect_with requires returning figment::Result (large Err variant).
    #[allow(clippy::result_large_err)]
    fn file_then_env_layering() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("config.toml"),
            "[inference]
default_model = \"from-file\"
max_parallel = 4
",
        )
        .unwrap();

        figment::Jail::expect_with(|jail| {
            // File overrides defaults; untouched fields keep defaults.
            let cfg = BrainConfig::load_from(dir.path()).unwrap();
            assert_eq!(cfg.inference.default_model, "from-file");
            assert_eq!(cfg.inference.max_parallel, 4);
            assert_eq!(cfg.inference.ollama_url, "http://localhost:11434");

            // Env overrides the file; `__` nests, `_` stays inside field names.
            jail.set_env("PALEXUS_BRAIN_INFERENCE__DEFAULT_MODEL", "from-env");
            jail.set_env("PALEXUS_BRAIN_CONFIG_DIR", "ignored-not-a-field");
            let cfg = BrainConfig::load_from(dir.path()).unwrap();
            assert_eq!(cfg.inference.default_model, "from-env");
            assert_eq!(cfg.inference.max_parallel, 4);
            Ok(())
        });
    }

    #[test]
    fn save_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let mut cfg = BrainConfig::default();
        cfg.sync.branch = "trunk".into();
        let path = cfg.save_to(dir.path()).unwrap();
        let loaded = BrainConfig::load_from_file(&path).unwrap();
        assert_eq!(loaded.sync.branch, "trunk");
    }
}
