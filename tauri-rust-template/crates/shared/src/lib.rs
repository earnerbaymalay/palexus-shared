//! Shared Utilities for Tauri Projects
//! Common configuration, error handling, and utilities used across all crates.

pub mod config;
pub mod error;
pub mod crypto;
pub mod fs;
pub mod logging;

pub use config::AppConfig;
pub use error::{Error, Result};