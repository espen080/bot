use std::io::{self, Read};

use bot::{
    core::{agent::Agent, tool::ReadFileTool},
    provider::openai::OpenAiModel,
};

fn main() {
    let model = OpenAiModel::new(
        "https://terra.tail6808cd.ts.net",
        "dummy",
        "ggml-org/NemoChonk-Nano-95B-A7B-Preview-GGUF:Q2_K",
        Vec::new(),
    );
    let read_file = ReadFileTool {};
    let mut agent = Agent::new(model, vec![Box::new(read_file)], 5);
    loop {
        let mut input = String::new();
        io::stdin()
            .read_to_string(&mut input)
            .expect("Failed to read input");
        println!("{}", agent.run(input.as_str()));
    }
}
