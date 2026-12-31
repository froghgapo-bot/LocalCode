use super::Tool;
use async_trait::async_trait;
use std::path::Path;

pub struct EditFile;

fn normalize(s: &str) -> String {
    s.replace("\r\n", "\n")
}

#[async_trait]
impl Tool for EditFile {
    fn name(&self) -> &str {
        "edit_file"
    }
    fn description(&self) -> &str {
        "Edits a file: replaces unique old_text with new_text. Creates file if it does not exist."
    }
    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "File path"},
                "old_text": {"type": "string", "description": "Unique text to replace"},
                "new_text": {"type": "string", "description": "Replacement or new file content"}
            },
            "required": ["path", "new_text"]
        })
    }
    async fn execute(&self, _args: serde_json::Value) -> Result<String, String> {
        let path_str = _args["path"].as_str().ok_or("missing path")?;
        let new_text = _args["new_text"].as_str().ok_or("missing new_text")?;
        let path = Path::new(path_str);

        if !path.exists() {
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(path, new_text).map_err(|e| e.to_string())?;
            return Ok(format!("created {}", path_str));
        }

        let old_text = _args["old_text"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or("missing old_text")?;
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let crlf = text.contains("\r\n");
        let text = normalize(&text);
        let old_text = normalize(old_text);
        let new_text = normalize(new_text);

        let count = text.matches(&old_text).count();
        if count == 0 {
            return Err("old_text not found".to_string());
        }
        if count > 1 {
            return Err(format!("old_text matches {} times", count));
        }

        let result = text.replacen(&old_text, &new_text, 1);
        let result = if crlf {
            result.replace('\n', "\r\n")
        } else {
            result
        };
        std::fs::write(path, result).map_err(|e| e.to_string())?;
        Ok(format!("edited {}", path_str))
    }
}
