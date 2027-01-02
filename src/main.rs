mod bot;
mod memory;
mod model;
mod tool;

use std::io::{self, Read};

fn main() {
    let memory = memory::Memory::new();
    let model = model::Model::new(
        "https://terra.tail6808cd.ts.net",
        "dummy",
        "ggml-org/NemoChonk-Nano-95B-A7B-Preview-GGUF:Q2_K",
    );
    let read_file = tool::ReadFileTool {};
    let mut bot = bot::Bot::new(model, vec![Box::new(read_file)], memory, 5);
    loop {
        let mut input = String::new();
        io::stdin()
            .read_to_string(&mut input)
            .expect("Failed to read input");
        println!("{}", bot.answer(input.as_str()));
    }
}
