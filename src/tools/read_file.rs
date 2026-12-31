use super::Tool;
use async_trait::async_trait;

pub struct ReadFile;

#[async_trait]
impl Tool for ReadFile {
    fn name(&self) -> &str {
        "read_file"
    }
    fn description(&self) -> &str {
        "Reads a file"
    }
    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "field": {"type": "string", "description": "File path"}
            },
            "required": ["field"]
        })
    }
    async fn execute(&self, _args: serde_json::Value) -> Result<String, String> {
        let arg = _args["field"].as_str().ok_or("missing_field")?;
        let path = std::path::Path::new(arg);
        std::fs::read_to_string(path).map_err(|e| e.to_string())
    }
}
