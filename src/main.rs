mod ollama;
mod types;

mod agent;

mod tools;

use types::Message;

#[tokio::main]
async fn main() {
    let url = "http://localhost:11434/api/chat";
    let client = reqwest::Client::new();

    let registry = tools::ToolRegistry::new();

    let tools_json = serde_json::Value::Array(
        registry
            .all()
            .iter()
            .map(|tool| {
                serde_json::json!({
                    "type": "function",
                    "function": {
                        "name": tool.name(),
                        "description": tool.description(),
                        "parameters": tool.parameters()
                    }
                })
            })
            .collect(),
    );

    let messages = vec![Message {
        role: "user".to_string(),
        content: "".to_string(),
        tool_calls: None,
        thinking: None,
        tool_name: None,

        images: None,
    }];

    match agent::run(
        &client,
        url,
        "abliterant/qwen3.5-rana:9b",
        &registry,
        &tools_json,
        messages,
        16384,
    )
    .await
    {
        Ok(_) => {} //msg.content),
        Err(e) => eprintln!("agent error: {}", e),
    }
}
