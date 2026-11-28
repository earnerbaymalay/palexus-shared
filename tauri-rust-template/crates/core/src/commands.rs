//! Tauri commands invokable from the frontend via `invoke("<name>", args)`.

use crate::state::AppState;
use serde::Serialize;
use tauri::State;
use tauri_shared::{config::AppConfig, error::Result};

/// Simple greeting command for testing the IPC round trip.
#[tauri::command]
pub async fn greet(name: String) -> Result<String> {
    tracing::info!("Greeting requested for: {}", name);
    Ok(format!("Hello, {}! Welcome to the Tauri app.", name))
}

/// Current application configuration.
#[tauri::command]
pub async fn get_config(state: State<'_, AppState>) -> Result<AppConfig> {
    Ok(state.config().await)
}

/// Replace the configuration and persist it to `config.toml`.
#[tauri::command]
pub async fn set_config(state: State<'_, AppState>, config: AppConfig) -> Result<()> {
    tracing::info!("Updating configuration");
    state.set_config(config).await
}

#[derive(Debug, Serialize)]
pub struct SystemInfo {
    pub os: &'static str,
    pub arch: &'static str,
    pub app_version: &'static str,
    pub tauri_version: &'static str,
    pub cpus: usize,
}

/// Basic platform info for the about panel.
#[tauri::command]
pub fn system_info() -> SystemInfo {
    SystemInfo {
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        app_version: env!("CARGO_PKG_VERSION"),
        tauri_version: tauri::VERSION,
        cpus: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_greet() {
        assert_eq!(greet("World".into()).await.unwrap(), "Hello, World! Welcome to the Tauri app.");
    }

    #[test]
    fn test_system_info() {
        let info = system_info();
        assert_eq!(info.os, std::env::consts::OS);
        assert!(info.cpus >= 1);
    }
}
