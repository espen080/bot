use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::tool::Tool;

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

fn to_api_message(message: &Message) -> Value {
    match message {
        Message::User(content) => json!({
            "role": "user",
            "content": content,
        }),
        Message::Assistant(content) => json!({
            "role": "assistant",
            "content": content,
        }),
        Message::ToolCall {
            id,
            name,
            arguments,
        } => json!({
            "role": "assistant",
            "content": null,
            "tool_calls": [{
                "id": id,
                "type": "function",
                "function": {
                    "name": name,
                    "arguments": arguments,
                },
            }],
        }),
        Message::ToolResult { id, result } => json!({
            "role": "tool",
            "tool_call_id": id,
            "content": result,
        }),
    }
}

pub struct Model {
    http: ureq::Agent,
    url: String,
    api_key: String,
    model: String,
}

impl Model {
    pub fn new(base_url: &str, api_key: &str, model: &str) -> Self {
        Self {
            http: ureq::Agent::new_with_defaults(),
            url: format!("{}/chat/completions", base_url.trim_end_matches('/')),
            api_key: api_key.to_owned(),
            model: model.to_owned(),
        }
    }

    pub fn respond(&mut self, history: &[Message]) -> ModelOutput {
        let messages: Vec<Value> = history.iter().map(to_api_message).collect();

        let mut payload = json!({
            "model": self.model.as_str(),
            "messages": messages,
        });

        // if !tools.is_empty() {
        //     payload["tools"] = Value::Array(tools.clone());
        //     payload["tool_choice"] = json!("auto");
        // }

        let body = serde_json::to_string(&payload).expect("serialize request");

        let mut response = self
            .http
            .post(&self.url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .send(&body)
            .expect("API request failed");

        let response_body = response
            .body_mut()
            .read_to_string()
            .expect("read response body");

        let value: Value = serde_json::from_str(&response_body).expect("parse response JSON");

        let message = value
            .pointer("/choices/0/message")
            .expect("response has no choices[0].message");

        if let Some(call) = message.get("tool_calls").and_then(|calls| calls.get(0)) {
            return ModelOutput::ToolCall {
                id: call["id"]
                    .as_str()
                    .expect("missing tool call id")
                    .to_owned(),
                name: call["function"]["name"]
                    .as_str()
                    .expect("missing function name")
                    .to_owned(),
                arguments: call["function"]["arguments"]
                    .as_str()
                    .expect("missing function arguments")
                    .to_owned(),
            };
        }

        ModelOutput::Text(message["content"].as_str().unwrap_or_default().to_owned())
    }
}
