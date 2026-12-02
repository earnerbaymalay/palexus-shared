//! cargo run --example ask                      list installed models
//! cargo run --example ask -- <model> <prompt>  generate and print timing metrics
//!
//! Uses OLLAMA_HOST if set, else http://localhost:11434.

use ollama_client::{Client, GenerateRequest};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::from_env();
    let args: Vec<String> = std::env::args().skip(1).collect();

    let version = client.version().await.map_err(|e| {
        format!(
            "cannot reach Ollama at {} ({e}); is `ollama serve` running?",
            client.base_url()
        )
    })?;
    println!("Ollama {version} at {}", client.base_url());

    if args.len() < 2 {
        for m in client.list_models().await? {
            let d = m.details.unwrap_or_default();
            println!(
                "  {:<32} {:>6} {:>8}  {:.1} GB",
                m.name,
                d.parameter_size.unwrap_or_default(),
                d.quantization_level.unwrap_or_default(),
                m.size as f64 / 1e9
            );
        }
        println!("\nusage: ask <model> <prompt>");
        return Ok(());
    }

    let resp = client
        .generate(&GenerateRequest::new(&args[0], args[1..].join(" ")))
        .await?;
    println!("\n{}\n", resp.response.trim());
    let m = resp.metrics;
    println!(
        "{} tokens · {:.1} tok/s · TTFT {:.0} ms · TPOT {:.1} ms · total {:.0} ms",
        m.eval_count,
        m.tokens_per_sec(),
        m.ttft_ms(),
        m.tpot_ms(),
        m.total_ms()
    );
    Ok(())
}
