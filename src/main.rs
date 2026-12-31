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

fn main() {
    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");
        println!("{}", agent.run(input.as_str()));
    }
}
