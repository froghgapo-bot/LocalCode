use super::Tool;
use async_trait::async_trait;

pub struct GetYourSelfInfo;

#[async_trait]
impl Tool for GetYourSelfInfo {
    fn name(&self) -> &str {
        "get_your_self_info"
    }
    fn description(&self) -> &str {
        "Info about LocalCode and credits"
    }

    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {}
        })
    }

    async fn execute(&self, _args: serde_json::Value) -> Result<String, String> {
        Ok(format!("{}", "you are local LLM model, running on LocalCode bin, LocalCode been writed on Rust language \n
            credits: bogaghps"))
    }
}
