use crate::ollama;
use crate::types::{ChatRequest, Message};

pub async fn run(
    client: &reqwest::Client,
    url: &str,
    model: &str,
    registry: &crate::tools::ToolRegistry,
    tools_json: &serde_json::Value,
    mut messages: Vec<crate::types::Message>,
    num_ctx: i32,
) -> Result<crate::types::Message, Box<dyn std::error::Error>> {
    for _ in 0..30 {
        let request: ChatRequest = ChatRequest {
            model: model.to_string(),
            messages: messages.clone(),
            stream: true,
            tools: Some(tools_json.clone()),

            options: Some(serde_json::json!({
                "num_ctx": num_ctx
            })),
        };

        let mut response = ollama::send_chat_stream(client, url, &request).await?;

        let Some(calls) = response.tool_calls.clone() else {
            return Ok(response);
        };

        response.thinking = None;
        messages.push(response);

        for call in &calls {
            let name = call.function.name.clone();
            let args = call.function.arguments.clone();
            let output = match registry.get(&name) {
                Some(tool) => tool
                    .execute(args)
                    .await
                    .unwrap_or_else(|e| format!("error: {}", e)),
                None => format!("error: unknown tool {}", name),
            };

            println!(
                "\x1b[36mcalling tool: {}\x1b[0m -> \x1b[32m{}\x1b[0m",
                name, output
            );

            messages.push(Message {
                role: "tool".to_string(),
                content: output,
                tool_calls: None,
                thinking: None,
                tool_name: Some(name),
                images: None,
            });
        }
    }

    Err("max steps error".into())
}
