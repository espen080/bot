use std::collections::HashMap;

enum Message {
    User(String),
    Assistant(String),
    Tool { name: String, result: String },
}

enum ModelOutput {
    Text(String),
    ToolCall {
        name: String,
        arguments: String, // Provider-specific encoding, e.g. JSON
    },
}

trait Model {
    fn respond(&mut self, history: &[Message]) -> ModelOutput;
}

trait Tool {
    fn name(&self) -> &str;
    fn call(&self, arguments: &str) -> Result<String, String>;
}

struct Agent<M> {
    model: M,
    tools: HashMap<String, Box<dyn Tool>>,
    max_steps: usize,
}

impl<M: Model> Agent<M> {
    fn new(model: M, tools: Vec<Box<dyn Tool>>, max_steps: usize) -> Self {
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

    fn run(&mut self, input: &str) -> String {
        let mut history = vec![Message::User(input.to_owned())];

        for _ in 0..self.max_steps {
            match self.model.respond(&history) {
                ModelOutput::Text(text) => {
                    history.push(Message::Assistant(text.clone()));
                    return text;
                }

                ModelOutput::ToolCall { name, arguments } => {
                    let result = match self.tools.get(&name) {
                        Some(tool) => tool
                            .call(&arguments)
                            .unwrap_or_else(|error| format!("error: {error}")),
                        None => format!("error: unknown tool {name}"),
                    };

                    history.push(Message::Assistant(format!("call {name} with {arguments}")));
                    history.push(Message::Tool { name, result });
                }
            }
        }

        "maximum steps reached".to_owned()
    }
}

// Example tool
struct Add;

impl Tool for Add {
    fn name(&self) -> &str {
        "add"
    }

    fn call(&self, _arguments: &str) -> Result<String, String> {
        Ok("5".to_owned())
    }
}

// Example model: replace this with your LLM API client.
struct DemoModel;

impl Model for DemoModel {
    fn respond(&mut self, history: &[Message]) -> ModelOutput {
        let has_tool_result = history
            .iter()
            .any(|message| matches!(message, Message::Tool { .. }));

        if has_tool_result {
            ModelOutput::Text("The tool returned 5".to_owned())
        } else {
            ModelOutput::ToolCall {
                name: "add".to_owned(),
                arguments: r#"{"a": 2, "b": 3}"#.to_owned(),
            }
        }
    }
}

fn main() {
    let mut agent = Agent::new(
        DemoModel,
        vec![Box::new(Add)],
        4, // Maximum model/tool iterations
    );

    println!("{}", agent.run("What is 2 + 3?"));
}
