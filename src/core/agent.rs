use std::collections::HashMap;

use crate::core::io::{Message, ModelOutput};
use crate::core::tool::Tool;
use crate::provider::Model;

pub struct Agent<M> {
    model: M,
    tools: HashMap<String, Box<dyn Tool>>,
    max_steps: usize,
}

impl<M: Model> Agent<M> {
    pub fn new(model: M, tools: Vec<Box<dyn Tool>>, max_steps: usize) -> Self {
        let mut tool_map = HashMap::new();

        for tool in tools {
            let name = tool.name().to_owned();
            tool_map.insert(name, tool);
        }

        Self {
            model,
            tools: tool_map,
            max_steps,
        }
    }

    pub fn run(&mut self, input: &str) -> String {
        let mut history = vec![Message::User(input.to_owned())];

        for _ in 0..self.max_steps {
            match self.model.respond(&history) {
                ModelOutput::Text(text) => {
                    history.push(Message::Assistant(text.clone()));
                    return text;
                }
                ModelOutput::ToolCall {
                    id,
                    name,
                    arguments,
                } => {
                    let result = match self.tools.get(&name) {
                        Some(tool) => tool
                            .call(&arguments)
                            .unwrap_or_else(|error| format!("error: {error}")),
                        None => format!("error: unknown tool {name}"),
                    };

                    history.push(Message::ToolCall {
                        id: id.clone(),
                        name,
                        arguments,
                    });
                    history.push(Message::ToolResult { id, result });
                }
            }
        }

        "maximum steps reached".to_owned()
    }
}
