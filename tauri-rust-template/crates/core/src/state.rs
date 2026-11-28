//! Application State Management
//! Handles global application state shared between commands and the frontend.

use std::sync::Arc;
use tokio::sync::RwLock;
use tauri_shared::{config::AppConfig, error::Result};

/// Global application state
#[derive(Debug, Clone)]
pub struct AppState {
    pub config: Arc<RwLock<AppConfig>>,
    // Add more state fields as needed:
    // pub database: Arc<Database>,
    // pub cache: Arc<Cache>,
    // pub event_bus: Arc<EventBus>,
}

impl AppState {
    /// Create a new application state with the given configuration
    pub fn new(config: AppConfig) -> Self {
        Self {
            config: Arc::new(RwLock::new(config)),
        }
    }

    /// Get a clone of the current configuration
    pub async fn config(&self) -> AppConfig {
        self.config.read().await.clone()
    }

    /// Persist the configuration, then make it current (memory never runs ahead of disk).
    pub async fn set_config(&self, config: AppConfig) -> Result<()> {
        let mut current = self.config.write().await;
        config.save()?;
        *current = config;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_app_state() {
        let config = AppConfig::default();
        let state = AppState::new(config.clone());

        let current = state.config().await;
        assert_eq!(current.app.name, config.app.name);
    }
}