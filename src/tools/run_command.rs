use super::Tool;
use async_trait::async_trait;
use tokio::process::Command;
pub struct RunCommand;

#[async_trait]
impl Tool for RunCommand {
    fn name(&self) -> &str {
        "run_command"
    }
    fn description(&self) -> &str {
        "Runs a shell command"
    }

    fn parameters(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "command": {"type": "string", "description": "Shell command"}
            },
            "required": ["command"]
        })
    }

    async fn execute(&self, _args: serde_json::Value) -> Result<String, String> {
        let command = _args["command"].as_str().ok_or("missing command")?;
        //let first = command.split_whitespace().next().unwrap_or("");
        //let allowed = ["cargo", "git", "ls", "dir", "type", "cat", "echo"];
        //if !allowed.contains(&first) {
        //    return Err(format!("command not allowed: {}", first));
        //}

        let mut cmd = if cfg!(windows) {
            let mut c = Command::new("cmd");
            c.args(["/C", command]);
            c
        } else {
            let mut c = Command::new("sh");
            c.args(["-c", command]);
            c
        };

        let output = cmd.output().await.map_err(|e| e.to_string())?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let code = output.status.code().unwrap_or(-1);

        let limit = 50_000;
        let stdout = if stdout.len() > limit {
            &stdout[..limit]
        } else {
            &stdout
        };
        let stderr = if stderr.len() > limit {
            &stderr[..limit]
        } else {
            &stderr
        };
        Ok(format!(
            "exit code: {}\nstdout:\n{}\nstderr:\n{}",
            code, stdout, stderr
        ))
    }
}
