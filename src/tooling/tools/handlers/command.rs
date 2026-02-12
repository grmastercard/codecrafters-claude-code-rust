
use crate::tooling::spec::{BoxFuture, ToolHandlerArgument};
use std::process::Command;

pub fn bash(args: ToolHandlerArgument) -> BoxFuture<'static, serde_json::Value> {
    Box::pin(async move {
        args.get("command")
            .and_then(|v| v.as_str())
            .map(|command| {
               let output = Command::new("bash")
                    .arg(command)
                    .output()
                    .expect("Failed to execute command");

                if !output.stdout.is_empty() {
                    serde_json::Value::String(String::from_utf8_lossy(&output.stdout).to_string())
                } else {
                    serde_json::Value::String(String::from_utf8_lossy(&output.stderr).to_string())
                }
            })
            .unwrap_or_else(|| serde_json::Value::String("Missing 'command' argument".to_string()))
    })
}   