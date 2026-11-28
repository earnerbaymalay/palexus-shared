# ollama-client

Small async Rust client for a local [Ollama](https://ollama.com) server, shared across projects (PromptPack eval runner, HWCert `llm-bench`, terminal replay embeddings, ...).

- `version()` (health check), `list_models()`, `generate()`, `chat()`, `embed()`
- Non-streaming; every response carries `Metrics` with `tokens_per_sec()`, `ttft_ms()`, `tpot_ms()`, `total_ms()`
- Ollama's error body (`{"error": "model 'x' not found"}`) surfaces as `Error::Api { status, message }`
- `Client::from_env()` honours `OLLAMA_HOST`, like the Ollama CLI

## Use

```toml
[dependencies]
ollama-client = { path = "../shared/ollama-client" }
```

```rust
use ollama_client::{ChatRequest, Client, GenerateRequest, Message, Options};

let client = Client::from_env();
let resp = client
    .generate(&GenerateRequest::new("qwen2.5-coder:1.5b", "Explain borrowck in one line")
        .options(Options { temperature: Some(0.2), max_tokens: Some(64), ..Default::default() }))
    .await?;
println!("{} ({:.1} tok/s, TTFT {:.0} ms)", resp.response, resp.metrics.tokens_per_sec(), resp.metrics.ttft_ms());

let chat = client.chat(&ChatRequest::new("qwen3.5:2b", vec![Message::user("2+2?")])).await?;
let vectors = client.embed("nomic-embed-text", &["hello".into()]).await?;
```

## Try it

```bash
ollama serve                                   # in another terminal
cargo run --example ask                        # list installed models
cargo run --example ask -- qwen2.5-coder:1.5b "Write a Rust add fn"
cargo test                                     # mock-server tests, no Ollama needed
```
