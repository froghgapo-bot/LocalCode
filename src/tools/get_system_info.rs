use super::Tool;
use async_trait::async_trait;

pub struct GetSystemInfo;

#[async_trait]
impl Tool for GetSystemInfo {
    fn name(&self) -> &str {
        "get_system_info"
    }

    fn description(&self) -> &str {
        "OS and CPU architecture"
    }

    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {}
        })
    }

    async fn execute(&self, _args: serde_json::Value) -> Result<String, String> {
        Ok(format!(
            "{}, {}",
            std::env::consts::OS,
            std::env::consts::ARCH
        ))
    }
}
