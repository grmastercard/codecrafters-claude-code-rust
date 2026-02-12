use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::{Value, json};
use std::{env, process};
use codecrafters_claude_code::tooling::tools::{ToolsManager, read::Read};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let tools_manager = ToolsManager::new();
    let tools_specifications = tools_manager.json();

    let base_url = env::var("OPENROUTER_BASE_URL")
        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());

    let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!("OPENROUTER_API_KEY is not set");
        process::exit(1);
    });

    let config = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);

    let client = Client::with_config(config);
    let mut messages: Vec<serde_json::Value> = vec![];
    messages.push(json!({
        "role": "user",
        "content": args.prompt
    }));
    let mut should_loop = true;

    while should_loop {
        #[allow(unused_variables)]
        let response: Value = client
            .chat()
            .create_byot(json!({
                "messages": messages,
                "model": "anthropic/claude-haiku-4.5",
                "tools": tools_specifications
            }))
            .await?;

        // You can use print statements as follows for debugging, they'll be visible when running tests.
        eprintln!("Logs from your program will appear here!");

        // TODO: Uncomment the lines below to pass the first stage
        if let Some(content) = response["choices"][0]["message"]["content"].as_str() {
            if !content.is_empty() {
                println!("{}", content);
            }
        }
        
        if let Some(tool_calls) = response["choices"][0]["message"]["tool_calls"].as_array() {
            for tool_call in tool_calls {
                if let Some(tool_call_function) = tool_call["function"].as_object() {
                    let tool_name = tool_call_function["name"].as_str().unwrap().to_string();
                    let arguments = tool_call_function["arguments"].as_str().unwrap();
                    let output = tools_manager.execute(tool_name, serde_json::from_str(arguments).unwrap()).await;
                    if let Some(output_value) = output {
                        if let Some(content) = output_value.as_str() {
                            print!("{}", content);
                        } else {
                            print!("{}", output_value);
                        }
                    }
                }
            }           
        } else {
            should_loop = false;
        }

        messages.push(response["choices"][0]["message"].clone());
    }
    

    Ok(())
}
