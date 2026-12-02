//! Exercises the client against a one-shot mock HTTP server (no Ollama needed).

use ollama_client::{ChatRequest, Client, Error, GenerateRequest, Message, Options, Role};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Serve exactly one request with `status` + `body`; returns the base URL and
/// a handle yielding the raw request text.
async fn mock(
    status: &'static str,
    body: &'static str,
) -> (String, tokio::task::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let handle = tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        // Read headers, then Content-Length bytes of body.
        loop {
            let n = sock.read(&mut chunk).await.unwrap();
            buf.extend_from_slice(&chunk[..n]);
            let text = String::from_utf8_lossy(&buf);
            if let Some(end) = text.find("\r\n\r\n") {
                let len = text[..end]
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|v| v.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                if buf.len() >= end + 4 + len {
                    break;
                }
            }
            if n == 0 {
                break;
            }
        }
        let resp = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        sock.write_all(resp.as_bytes()).await.unwrap();
        String::from_utf8_lossy(&buf).into_owned()
    });
    (url, handle)
}

#[tokio::test]
async fn generate_sends_options_and_parses_metrics() {
    let (url, req) = mock(
        "200 OK",
        r#"{"model":"m","response":"hi","done":true,"done_reason":"stop",
            "total_duration":3000000000,"load_duration":500000000,
            "prompt_eval_count":10,"prompt_eval_duration":250000000,
            "eval_count":20,"eval_duration":2000000000}"#,
    )
    .await;

    let opts = Options {
        temperature: Some(0.2),
        max_tokens: Some(64),
        ..Default::default()
    };
    let resp = Client::new(&url)
        .generate(
            &GenerateRequest::new("m", "say hi")
                .system("be brief")
                .options(opts),
        )
        .await
        .unwrap();

    assert_eq!(resp.response, "hi");
    assert_eq!(resp.metrics.tokens_per_sec(), 10.0);
    assert_eq!(resp.metrics.ttft_ms(), 750.0);
    assert_eq!(resp.metrics.tpot_ms(), 100.0);

    let raw = req.await.unwrap();
    assert!(raw.starts_with("POST /api/generate "));
    let body: serde_json::Value =
        serde_json::from_str(&raw[raw.find("\r\n\r\n").unwrap() + 4..]).unwrap();
    assert_eq!(body["stream"], false);
    assert_eq!(body["system"], "be brief");
    assert_eq!(body["options"]["num_predict"], 64);
    assert!(
        body["options"].get("top_k").is_none(),
        "unset options must be omitted"
    );
}

#[tokio::test]
async fn chat_round_trips_messages() {
    let (url, _req) = mock(
        "200 OK",
        r#"{"model":"m","message":{"role":"assistant","content":"4"},"done":true}"#,
    )
    .await;
    let resp = Client::new(&url)
        .chat(&ChatRequest::new(
            "m",
            vec![Message::system("math"), Message::user("2+2?")],
        ))
        .await
        .unwrap();
    assert_eq!(resp.message.role, Role::Assistant);
    assert_eq!(resp.message.content, "4");
    assert_eq!(
        resp.metrics.tokens_per_sec(),
        0.0,
        "missing metrics default to zero"
    );
}

#[tokio::test]
async fn api_error_message_is_surfaced() {
    let (url, _req) = mock("404 Not Found", r#"{"error":"model 'nope' not found"}"#).await;
    let err = Client::new(&url)
        .generate(&GenerateRequest::new("nope", "x"))
        .await
        .unwrap_err();
    match err {
        Error::Api { status, message } => {
            assert_eq!(status, 404);
            assert_eq!(message, "model 'nope' not found");
        }
        other => panic!("expected Api error, got {other:?}"),
    }
}

#[tokio::test]
async fn list_models_and_bare_host_url() {
    let (url, req) = mock(
        "200 OK",
        r#"{"models":[{"name":"qwen2.5-coder:1.5b","size":986000000,
            "details":{"family":"qwen2","parameter_size":"1.5B","quantization_level":"Q4_K_M"}}]}"#,
    )
    .await;
    let bare = url.trim_start_matches("http://");
    let models = Client::new(bare).list_models().await.unwrap();
    assert_eq!(models[0].name, "qwen2.5-coder:1.5b");
    assert_eq!(
        models[0]
            .details
            .as_ref()
            .unwrap()
            .quantization_level
            .as_deref(),
        Some("Q4_K_M")
    );
    assert!(req.await.unwrap().starts_with("GET /api/tags "));
}

#[tokio::test]
async fn embed_returns_one_vector_per_input() {
    let (url, req) = mock(
        "200 OK",
        r#"{"model":"e","embeddings":[[0.1,0.2],[0.3,0.4]]}"#,
    )
    .await;
    let input = vec!["a".to_string(), "b".to_string()];
    let vecs = Client::new(&url).embed("e", &input).await.unwrap();
    assert_eq!(vecs, vec![vec![0.1, 0.2], vec![0.3, 0.4]]);
    let raw = req.await.unwrap();
    assert!(raw.starts_with("POST /api/embed "));
    assert!(raw.ends_with(r#"{"model":"e","input":["a","b"]}"#));
}
