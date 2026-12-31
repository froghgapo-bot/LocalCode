use super::Tool;
use async_trait::async_trait;

use std::path::{Path, PathBuf};

const LIMIT: usize = 500;

pub struct ListPaths;

fn format_path(path: &Path, is_dir: bool) -> String {
    let mut s = path.to_string_lossy().replace('\\', "/");
    if let Some(rest) = s.strip_prefix("./") {
        s = rest.to_string();
    }
    if is_dir {
        s.push('/');
    }
    s
}

fn walk(
    dir: &Path,
    recursive: bool,
    pattern: Option<&str>,
    out: &mut Vec<String>,
    truncated: &mut bool,
) {
    let mut entries: Vec<_> = match std::fs::read_dir(dir) {
        Ok(rd) => rd.filter_map(|e| e.ok()).collect(),
        Err(_) => return,
    };
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        if out.len() >= LIMIT {
            *truncated = true;
            return;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let file_type = match entry.file_type() {
            Ok(t) => t,
            Err(_) => continue,
        };
        let is_dir = file_type.is_dir();
        if is_dir && (name.starts_with('.') || name == "target") {
            continue;
        }
        let path: PathBuf = entry.path();
        let matches = pattern.map_or(true, |p| name.to_lowercase().contains(p));
        if matches {
            out.push(format_path(&path, is_dir));
        }
        if recursive && is_dir {
            walk(&path, recursive, pattern, out, truncated);
        }
    }
}

#[async_trait]
impl Tool for ListPaths {
    fn name(&self) -> &str {
        "list_paths"
    }

    fn description(&self) -> &str {
        "Lists files and dirs. Skips hidden dirs and target."
    }

    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "Directory, default '.'"},
                "recursive": {"type": "boolean", "description": "Include subdirs"},
                "pattern": {"type": "string", "description": "Name substring filter"}
            }
        })
    }

    async fn execute(&self, args: serde_json::Value) -> Result<String, String> {
        let path_str = args["path"].as_str().unwrap_or(".");
        let recursive = args["recursive"].as_bool().unwrap_or(false);
        let pattern = args["pattern"]
            .as_str()
            .map(|s| s.to_lowercase())
            .filter(|s| !s.is_empty());

        let path = Path::new(path_str);
        if !path.exists() {
            return Err(format!("path does not exist: {}", path_str));
        }
        if !path.is_dir() {
            return Err(format!("not a directory: {}", path_str));
        }
        std::fs::read_dir(path).map_err(|e| format!("cannot read directory {}: {}", path_str, e))?;

        let mut out = Vec::new();
        let mut truncated = false;
        walk(path, recursive, pattern.as_deref(), &mut out, &mut truncated);

        if out.is_empty() {
            return Ok("no matching paths".to_string());
        }
        if truncated {
            out.push(format!("... truncated, showing first {} results", LIMIT));
        }

        Ok(out.join("\n"))
    }
}
