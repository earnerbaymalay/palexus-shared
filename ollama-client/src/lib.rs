//! Async client for a local [Ollama](https://ollama.com) server.
//!
//! ```no_run
//! # async fn demo() -> Result<(), ollama_client::Error> {
//! use ollama_client::{Client, GenerateRequest};
//!
//! let client = Client::from_env(); // OLLAMA_HOST or http://localhost:11434
//! let resp = client.generate(&GenerateRequest::new("qwen2.5-coder:1.5b", "Say hi")).await?;
//! println!("{} ({:.1} tok/s)", resp.response, resp.metrics.tokens_per_sec());
//! # Ok(()) }
//! ```

mod client;
mod types;

pub use client::{Client, Error, DEFAULT_URL};
pub use types::*;
