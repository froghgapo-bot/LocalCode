use super::Tool;
use async_trait::async_trait;

pub struct ReadImage;

fn encode_base64(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

async fn ask_vision(model: &str, prompt: &str, image: String) -> Result<String, String> {
    let body = serde_json::json!({
        "model": model,
        "messages": [{
            "role": "user",
            "content": prompt,
            "images": [image]
        }],
        "stream": false,
        "think": false,
        "options": { "num_predict": 512 }
    });

    let response = reqwest::Client::new()
        .post("http://localhost:11434/api/chat")
        .json(&body)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let status = response.status();
    let text = response.text().await.map_err(|e| e.to_string())?;

    if !status.is_success() {
        return Err(format!("HTTP {}: {}", status, text));
    }

    let value: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;

    if let Some(err) = value["error"].as_str() {
        return Err(err.to_string());
    }

    value["message"]["content"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "empty vision response".to_string())
}

#[async_trait]
impl Tool for ReadImage {
    fn name(&self) -> &str {
        "read_image"
    }
    fn description(&self) -> &str {
        "Describes an image with a vision model"
    }
    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "Image path"},
                "model": {"type": "string", "description": "Vision model name. Find one via run_command: 'ollama list', then 'ollama show NAME' (needs vision capability)"},
                "prompt": {"type": "string", "description": "Question about image"}
            },
            "required": ["path", "model"]
        })
    }
    async fn execute(&self, _args: serde_json::Value) -> Result<String, String> {
        let path = _args["path"].as_str().ok_or("missing path")?;
        let model = _args["model"].as_str().ok_or("missing model")?;
        let prompt = _args["prompt"]
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or("describe the image");
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let image = encode_base64(&bytes);
        ask_vision(model, prompt, image).await
    }
}
