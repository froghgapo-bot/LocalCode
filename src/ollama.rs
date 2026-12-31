use crate::types::{ChatChunk, ChatRequest, Message};
use futures_util::StreamExt;

use std::io::{self, Write};

pub async fn send_chat_stream(
    client: &reqwest::Client,
    url: &str,
    request: &ChatRequest,
) -> Result<Message, Box<dyn std::error::Error>> {
    let response = client.post(url).json(request).send().await?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("HTTP {}: {}", status, body).into());
    }

    let mut stream = response.bytes_stream();

    let mut is_content = false;

    let mut result = Message {
        role: "assistant".to_string(),
        content: String::new(),
        tool_calls: None,
        thinking: Some(String::new()),
        tool_name: None,
        images: None,
    };

    let mut buffer = String::new();

    while let Some(value) = stream.next().await {
        let bytes = value?;
        buffer.push_str(&String::from_utf8_lossy(&bytes));

        while let Some(newline_pos) = buffer.find('\n') {
            let line = buffer[..newline_pos].trim().to_string();
            buffer.drain(..=newline_pos);

            if line.is_empty() {
                continue;
            }

            let chunk: ChatChunk = match serde_json::from_str(&line) {
                Ok(c) => c,
                Err(_) => continue,
            };

            if let Some(t) = &chunk.message.thinking {
                if !t.is_empty() {
                    result.thinking.as_mut().unwrap().push_str(t);
                    print!("{}", t);
                    io::stdout().flush()?;
                }
            }

            if !chunk.message.content.is_empty() {
                if !is_content {
                    println!("\n\n\x1b[1;33mANSWER PART:\x1b[0m\n");
                    is_content = true;
                }
                result.content.push_str(&chunk.message.content);
                print!("{}", chunk.message.content);
                io::stdout().flush()?;
            }

            if let Some(calls) = &chunk.message.tool_calls {
                result
                    .tool_calls
                    .get_or_insert_with(Vec::new)
                    .extend(calls.iter().cloned());
            }

            if chunk.done {
                if let (Some(eval_count), Some(eval_duration), Some(prompt_eval_count)) = (
                    chunk.eval_count,
                    chunk.eval_duration,
                    chunk.prompt_eval_count,
                ) {
                    let speed = eval_count as f64 / (eval_duration as f64 / 1_000_000_000.0);
                    let context = prompt_eval_count + eval_count;
                    println!("\nspeed: {:.2} t/s, context: {} tokens", speed, context);
                }
            }
        }
    }

    Ok(result)
}
