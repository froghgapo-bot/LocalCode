use super::Tool;
use async_trait::async_trait;

pub struct GetUserInfo;

#[async_trait]
impl Tool for GetUserInfo {
    fn name(&self) -> &str {
        "get_user_info"
    }

    fn description(&self) -> &str {
        "User info"
    }

    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "field": {"type": "string", "description": "user, dir or all"}
            },
            "required": ["field"]
        })
    }

    async fn execute(&self, _args: serde_json::Value) -> Result<String, String> {
        let field = _args["field"].as_str().ok_or("missing field")?;

        if field == "user" {
            return Ok(format!(
                "{}",
                std::env::var("USERNAME").unwrap_or_else(|_| "unknown".to_string())
            ));
        }
        if field == "dir" {
            let dir = std::env::current_dir()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| "unknown".to_string());
            return Ok(dir);
        }
        if field == "all" {
            let dir = std::env::current_dir()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| "unknown".to_string());
            let user = std::env::var("USERNAME").unwrap_or_else(|_| "unknown".to_string());
            return Ok(format!("{}, {}", dir, user));
        }
        Err("unknow arguments".to_string())
    }
}
