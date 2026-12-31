use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub enum Message {
    User(String),
    Assistant(String),
    ToolCall {
        id: String,
        name: String,
        arguments: String,
    },
    ToolResult {
        id: String,
        result: String,
    },
}

pub enum ModelOutput {
    Text(String),
    ToolCall {
        id: String,
        name: String,
        arguments: String,
    },
}
