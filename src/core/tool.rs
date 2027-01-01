pub trait Tool {
    fn name(&self) -> &str;
    fn call(&self, arguments: &str) -> Result<String, String>;
}

use serde::Deserialize;
use std::fs;

#[derive(Deserialize)]
struct ReadFileArgs {
    path: String,
}

pub struct ReadFileTool;

impl Tool for ReadFileTool {
    fn name(&self) -> &str {
        "read_file"
    }

    fn call(&self, arguments: &str) -> Result<String, String> {
        let args: ReadFileArgs =
            serde_json::from_str(arguments).map_err(|e| format!("Invalid arguments: {e}"))?;

        if args.path.trim().is_empty() {
            return Err("The file path cannot be empty".to_string());
        }

        fs::read_to_string(&args.path).map_err(|e| format!("Failed to read '{}': {e}", args.path))
    }
}
