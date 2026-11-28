//! Logging Utilities
//! Centralized logging configuration for the application.

use tracing_subscriber::{Layer, EnvFilter, fmt, prelude::*};
use crate::config::LogFormat;

/// Initialize tracing with the configured format
pub fn init_tracing() {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    let fmt_layer = fmt::layer()
        .with_target(true)
        .with_thread_ids(true)
        .with_thread_names(true)
        .with_file(true)
        .with_line_number(true);

    let _ = tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt_layer)
        .try_init();
}

/// Initialize tracing with a specific format
pub fn init_tracing_with_format(format: LogFormat) {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    let fmt_layer = match format {
        LogFormat::Json => fmt::layer()
            .json()
            .with_target(true)
            .with_thread_ids(true)
            .with_thread_names(true)
            .with_file(true)
            .with_line_number(true)
            .boxed(),
        LogFormat::Pretty => fmt::layer()
            .pretty()
            .with_target(true)
            .with_thread_ids(true)
            .with_thread_names(true)
            .with_file(true)
            .with_line_number(true)
            .boxed(),
        LogFormat::Compact => fmt::layer()
            .compact()
            .with_target(true)
            .with_thread_ids(true)
            .with_thread_names(true)
            .with_file(true)
            .with_line_number(true)
            .boxed(),
    };

    let _ = tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt_layer)
        .try_init();
}

/// JSON log layer appending to `path`; add it to a registry next to the console layer.
pub fn file_layer<S>(path: &std::path::Path) -> std::io::Result<impl Layer<S>>
where
    S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
{
    let file = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    Ok(fmt::layer().json().with_writer(std::sync::Mutex::new(file)).with_target(true))
}

/// Log an error with context
pub fn log_error(error: &crate::error::Error, context: &str) {
    tracing::error!(error = %error, context = context, "Operation failed");
}

/// Log a warning with context
pub fn log_warning(message: &str, context: &str) {
    tracing::warn!(message = message, context = context);
}

/// Log an info message with context
pub fn log_info(message: &str, context: &str) {
    tracing::info!(message = message, context = context);
}

/// Log a debug message with context
pub fn log_debug(message: &str, context: &str) {
    tracing::debug!(message = message, context = context);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init_tracing() {
        // Just ensure it doesn't panic
        init_tracing();
    }
}