use crate::types::*;
use serde::{de::DeserializeOwned, Serialize};
use std::time::Duration;

pub const DEFAULT_URL: &str = "http://localhost:11434";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Connection failure, timeout, or undecodable body.
    #[error("request to Ollama failed: {0}")]
    Http(#[from] reqwest::Error),
    /// Ollama answered with a non-2xx status (e.g. unknown model).
    #[error("Ollama returned {status}: {message}")]
    Api { status: u16, message: String },
}

#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    base_url: String,
}

impl Default for Client {
    fn default() -> Self {
        Self::new(DEFAULT_URL)
    }
}

impl Client {
    /// `base_url` like `http://localhost:11434`; a bare `host:port` gets `http://`.
    pub fn new(base_url: &str) -> Self {
        let mut base_url = base_url.trim().trim_end_matches('/').to_string();
        if !base_url.contains("://") {
            base_url = format!("http://{base_url}");
        }
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            // Generation on CPU can be slow; only bound connect, not the whole request.
            .build()
            .expect("reqwest client with static config");
        Self { http, base_url }
    }

    /// Uses `OLLAMA_HOST` if set (same variable the Ollama CLI reads), else localhost.
    pub fn from_env() -> Self {
        match std::env::var("OLLAMA_HOST") {
            Ok(host) if !host.trim().is_empty() => Self::new(&host),
            _ => Self::default(),
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Server version; doubles as a health check.
    pub async fn version(&self) -> Result<String, Error> {
        let v: VersionResponse = self.get("/api/version").await?;
        Ok(v.version)
    }

    /// Locally installed models.
    pub async fn list_models(&self) -> Result<Vec<ModelInfo>, Error> {
        let tags: TagsResponse = self.get("/api/tags").await?;
        Ok(tags.models)
    }

    pub async fn generate(&self, req: &GenerateRequest) -> Result<GenerateResponse, Error> {
        self.post("/api/generate", req).await
    }

    pub async fn chat(&self, req: &ChatRequest) -> Result<ChatResponse, Error> {
        self.post("/api/chat", req).await
    }

    /// One embedding vector per input string.
    pub async fn embed(&self, model: &str, input: &[String]) -> Result<Vec<Vec<f32>>, Error> {
        let resp: EmbedResponse = self
            .post("/api/embed", &EmbedRequest { model, input })
            .await?;
        Ok(resp.embeddings)
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, Error> {
        let resp = self
            .http
            .get(format!("{}{path}", self.base_url))
            .send()
            .await?;
        Self::decode(resp).await
    }

    async fn post<B: Serialize + ?Sized, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, Error> {
        let resp = self
            .http
            .post(format!("{}{path}", self.base_url))
            .json(body)
            .send()
            .await?;
        Self::decode(resp).await
    }

    async fn decode<T: DeserializeOwned>(resp: reqwest::Response) -> Result<T, Error> {
        let status = resp.status();
        if status.is_success() {
            return Ok(resp.json().await?);
        }
        let body = resp.text().await.unwrap_or_default();
        // Ollama errors look like {"error":"model 'x' not found"}.
        let message = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(str::to_string))
            .unwrap_or(body);
        Err(Error::Api {
            status: status.as_u16(),
            message,
        })
    }
}
