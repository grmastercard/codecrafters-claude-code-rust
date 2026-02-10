use std::collections::HashMap;

use crate::tooling::{spec::{LLMTool, LLMToolHandler, ToolHandlerArgument}, tools::read::Read};

pub mod read;


fn boxed<F, Fut>(f: F) -> LLMToolHandler
where
    F: Fn(ToolHandlerArgument) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = serde_json::Value> + Send + 'static,
{
    Box::new(move |args| Box::pin(f(args)))
}

pub struct ToolsManager {
    pub tools: Vec<Box<dyn LLMTool>>,
    handlers: HashMap<String, LLMToolHandler>
}

impl ToolsManager {
    pub fn new() -> Self {
        let mut instance = Self {
            tools: vec![ Box::new(Read::new())],
            handlers: HashMap::new()
        };

        instance.register_handler("Read".to_string(), boxed(|args| async move {
            args.get("file_path")
                .and_then(|v| v.as_str())
                .map(|file_path| {
                    let result = std::fs::read_to_string(file_path);
                    match result {
                        Ok(content) => serde_json::Value::String(content),
                        Err(e) => serde_json::Value::String(format!("Error reading file: {}", e)),
                    }
                })
                .unwrap_or_else(|| serde_json::Value::String("Missing 'file_path' argument".to_string()))
        }));

        instance
    }

    pub fn json(&self) -> Vec<serde_json::Value> {
        self.tools.iter().map(|t| t.json()).collect()
    }

    pub async fn execute(&self, tool_name: String, arguments: ToolHandlerArgument) -> Option<serde_json::Value> {
        if let Some(handler) = self.handlers.get(tool_name.as_str()) {
            Some(handler(arguments).await)
        } else {
            None
        }
    }

    pub fn register_handler(&mut self, tool_name: String, handler: LLMToolHandler) {
        self.handlers.insert(tool_name, handler);
    }
}