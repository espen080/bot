use std::collections::HashMap;

use crate::{
    memory::Memory,
    model::{Message, Model, ModelOutput},
    tool::Tool,
};

pub struct Bot {
    model: Model,
    tools: HashMap<String, Box<dyn Tool>>,
    memory: Memory,
    max_steps: usize,
}

impl Bot {
    pub fn new(model: Model, tools: Vec<Box<dyn Tool>>, memory: Memory, max_steps: usize) -> Self {
        let mut tool_map = HashMap::new();

        for tool in tools {
            let name = tool.name().to_owned();
            println!("{name}");
            tool_map.insert(name, tool);
        }

        Self {
            model,
            tools: tool_map,
            memory,
            max_steps,
        }
    }

    pub fn answer(&mut self, input: &str) -> String {
        self.memory.remember(Message::User(input.to_owned()));

        for _ in 0..self.max_steps {
            match self.model.respond(self.memory.recall()) {
                ModelOutput::Text(text) => {
                    self.memory.remember(Message::Assistant(text.clone()));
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

                    self.memory.remember(Message::ToolCall {
                        id: id.clone(),
                        name,
                        arguments,
                    });
                    self.memory.remember(Message::ToolResult { id, result });
                }
            }
        }

        "maximum steps reached".to_owned()
    }
}
