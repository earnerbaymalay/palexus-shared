//! Synchronization logic for palexus-brain configuration

use crate::config::{BrainConfig, ConflictStrategy, SyncSettings};
use crate::error::{Error, Result};
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{interval, Duration};
use tracing::{debug, error, info, warn};

/// Sync manager for palexus-brain
pub struct SyncManager {
    config: Arc<RwLock<BrainConfig>>,
    watcher: Option<RecommendedWatcher>,
    shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
}

impl SyncManager {
    /// Create a new sync manager
    pub fn new(config: Arc<RwLock<BrainConfig>>) -> Self {
        Self {
            config,
            watcher: None,
            shutdown_tx: None,
        }
    }

    /// Start the sync manager
    pub async fn start(&mut self) -> Result<()> {
        let (sync_enabled, auto_sync, interval_secs) = {
            let config = self.config.read().await;
            (
                config.sync.enabled,
                config.brain.auto_sync,
                config.brain.sync_interval_secs,
            )
        };

        if !sync_enabled {
            info!("Sync is disabled, not starting sync manager");
            return Ok(());
        }

        // Start file watcher
        self.start_file_watcher().await?;

        // Start periodic sync if auto_sync is enabled
        if auto_sync {
            self.start_periodic_sync(interval_secs).await?;
        }

        info!("Sync manager started");
        Ok(())
    }

    /// Stop the sync manager
    pub async fn stop(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        self.watcher = None;
        info!("Sync manager stopped");
    }

    /// Start file watcher for config directory
    async fn start_file_watcher(&mut self) -> Result<()> {
        let config = self.config.read().await;
        let config_dir = BrainConfig::config_dir()?;
        let sync_config = config.sync.clone();
        drop(config);

        let (tx, mut rx) = tokio::sync::mpsc::channel(100);
        let mut watcher = RecommendedWatcher::new(
            move |res: std::result::Result<Event, notify::Error>| {
                if let Ok(event) = res {
                    let _ = tx.blocking_send(event);
                }
            },
            Config::default(),
        )
        .map_err(|e| Error::Internal(format!("Failed to create watcher: {}", e)))?;

        watcher
            .watch(&config_dir, RecursiveMode::Recursive)
            .map_err(|e| Error::Internal(format!("Failed to watch directory: {}", e)))?;

        // Spawn event handler
        let config_arc = self.config.clone();
        tokio::spawn(async move {
            while let Some(event) = rx.recv().await {
                if let Err(e) = Self::handle_file_event(&config_arc, &sync_config, event).await {
                    error!("File watcher error: {}", e);
                }
            }
        });

        self.watcher = Some(watcher);
        debug!("File watcher started for {}", config_dir.display());
        Ok(())
    }

    /// Handle file system events
    async fn handle_file_event(
        config: &Arc<RwLock<BrainConfig>>,
        sync_config: &SyncSettings,
        event: Event,
    ) -> Result<()> {
        match event.kind {
            EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_) => {
                for path in event.paths {
                    // Check if path matches ignored patterns
                    if Self::is_ignored(&path, &sync_config.ignored_patterns) {
                        continue;
                    }

                    // Only care about config files
                    if let Some(ext) = path.extension() {
                        if matches!(
                            ext.to_str(),
                            Some("toml") | Some("yaml") | Some("yml") | Some("json")
                        ) {
                            debug!("Config file changed: {:?}", path);
                            // Trigger auto-commit if enabled
                            if sync_config.auto_commit {
                                if let Err(e) = Self::auto_commit(config, sync_config).await {
                                    error!("Auto-commit failed: {}", e);
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Check if path matches ignored patterns
    fn is_ignored(path: &Path, patterns: &[String]) -> bool {
        let path_str = path.to_string_lossy();
        patterns.iter().any(|p| {
            if p.contains('*') {
                // Simple glob matching
                let pattern = p.replace("*", "");
                path_str.contains(&pattern)
            } else {
                path_str.ends_with(p)
            }
        })
    }

    /// Auto-commit changes
    pub async fn auto_commit(
        _config: &Arc<RwLock<BrainConfig>>,
        sync_config: &SyncSettings,
    ) -> Result<()> {
        let config_dir = BrainConfig::config_dir()?;
        let remote_url = sync_config.remote_url.clone();
        let branch = sync_config.branch.clone();
        let commit_msg = sync_config
            .commit_message_template
            .replace("{timestamp}", &chrono::Utc::now().to_rfc3339());

        // Check if we're in a git repo
        if !config_dir.join(".git").exists() {
            return Ok(());
        }

        // Stage all changes
        let status = Command::new("git")
            .args(["add", "-A"])
            .current_dir(&config_dir)
            .status()
            .map_err(|e| Error::Internal(format!("git add failed: {}", e)))?;

        if !status.success() {
            return Ok(());
        }

        // Check if there are changes to commit
        let status = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(&config_dir)
            .output()
            .map_err(|e| Error::Internal(format!("git status failed: {}", e)))?;

        let output = String::from_utf8_lossy(&status.stdout);
        if output.trim().is_empty() {
            return Ok(()); // No changes
        }

        // Commit
        let status = Command::new("git")
            .args(["commit", "-m", &commit_msg])
            .current_dir(&config_dir)
            .status()
            .map_err(|e| Error::Internal(format!("git commit failed: {}", e)))?;

        if !status.success() {
            return Ok(());
        }

        // Push if enabled and remote configured
        if sync_config.auto_push {
            if let Some(remote) = remote_url {
                let status = Command::new("git")
                    .args(["push", &remote, &branch])
                    .current_dir(&config_dir)
                    .status()
                    .map_err(|e| Error::Internal(format!("git push failed: {}", e)))?;

                if status.success() {
                    info!("Pushed config changes to {}:{}", remote, branch);
                } else {
                    warn!("Failed to push config changes");
                }
            }
        }

        info!("Auto-committed config changes");
        Ok(())
    }

    /// Start periodic sync
    async fn start_periodic_sync(&mut self, interval_secs: u64) -> Result<()> {
        let config = self.config.clone();
        let (shutdown_tx, mut shutdown_rx) = tokio::sync::oneshot::channel();
        self.shutdown_tx = Some(shutdown_tx);

        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(interval_secs));
            loop {
                tokio::select! {
                    _ = interval.tick() => {
                        if let Err(e) = Self::periodic_sync(&config).await {
                            error!("Periodic sync failed: {}", e);
                        }
                    }
                    _ = &mut shutdown_rx => {
                        break;
                    }
                }
            }
        });

        Ok(())
    }

    /// Perform periodic sync
    async fn periodic_sync(config: &Arc<RwLock<BrainConfig>>) -> Result<()> {
        let config_guard = config.read().await;
        let sync_config = config_guard.sync.clone();
        drop(config_guard);

        if !sync_config.enabled {
            return Ok(());
        }

        // Pull remote changes if remote configured
        if let Some(remote_url) = sync_config.remote_url {
            let config_dir = BrainConfig::config_dir()?;
            let branch = sync_config.branch.clone();

            let status = Command::new("git")
                .args(["fetch", &remote_url, &branch])
                .current_dir(&config_dir)
                .status()
                .map_err(|e| Error::Internal(format!("git fetch failed: {}", e)))?;

            if status.success() {
                // Check if there are remote changes
                let output = Command::new("git")
                    .args(["rev-list", "HEAD..FETCH_HEAD", "--count"])
                    .current_dir(&config_dir)
                    .output()
                    .map_err(|e| Error::Internal(format!("git rev-list failed: {}", e)))?;

                let count = String::from_utf8_lossy(&output.stdout)
                    .trim()
                    .parse::<usize>()
                    .unwrap_or(0);
                if count > 0 {
                    info!("Remote has {} new commits, merging...", count);

                    let status = Command::new("git")
                        .args([
                            "merge",
                            "FETCH_HEAD",
                            "-m",
                            &format!(
                                "palexus-brain: merge remote changes - {}",
                                chrono::Utc::now().to_rfc3339()
                            ),
                        ])
                        .current_dir(&config_dir)
                        .status()
                        .map_err(|e| Error::Internal(format!("git merge failed: {}", e)))?;

                    if status.success() {
                        info!("Merged remote changes");
                    } else {
                        // Handle merge conflicts based on strategy
                        match sync_config.conflict_strategy {
                            ConflictStrategy::LocalWins => {
                                let _ = Command::new("git")
                                    .args(["merge", "--abort"])
                                    .current_dir(&config_dir)
                                    .status();
                                warn!("Merge conflict, aborted (local wins strategy)");
                            }
                            ConflictStrategy::RemoteWins => {
                                let _ = Command::new("git")
                                    .args(["reset", "--hard", "FETCH_HEAD"])
                                    .current_dir(&config_dir)
                                    .status();
                                warn!("Merge conflict, reset to remote (remote wins strategy)");
                            }
                            ConflictStrategy::Merge => {
                                warn!("Merge conflict, manual resolution required");
                            }
                            ConflictStrategy::Manual => {
                                warn!("Merge conflict, manual resolution required");
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Manually trigger a sync
    pub async fn sync_now(&self) -> Result<()> {
        let config = self.config.read().await;
        let sync_config = config.sync.clone();
        drop(config);

        if sync_config.enabled {
            if sync_config.remote_url.is_some() {
                Self::periodic_sync(&self.config).await?;
            }
            Self::auto_commit(&self.config, &sync_config).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_ignored() {
        let patterns = vec!["*.tmp".to_string(), ".DS_Store".to_string()];
        assert!(SyncManager::is_ignored(
            std::path::Path::new("test.tmp"),
            &patterns
        ));
        assert!(SyncManager::is_ignored(
            std::path::Path::new("folder/.DS_Store"),
            &patterns
        ));
        assert!(!SyncManager::is_ignored(
            std::path::Path::new("config.toml"),
            &patterns
        ));
    }
}
