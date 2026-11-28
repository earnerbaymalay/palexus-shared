//! palexus-brain-schema: configuration types, layered loading, JSON Schema
//! generation/validation, and git-backed config sync for palexus-brain.

pub mod config;
pub mod error;
pub mod schema;
pub mod sync;

pub use config::BrainConfig;
pub use error::{Error, Result};
