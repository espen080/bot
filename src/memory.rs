use crate::model::Message;

pub struct Memory {
    history: Vec<Message>,
}

impl Memory {
    pub fn new() -> Memory {
        Memory {
            history: Vec::new(),
        }
    }

    pub fn remember(&mut self, memory: Message) {
        self.history.push(memory);
    }

    pub fn recall(&self) -> &[Message] {
        &self.history
    }
}
