pub mod openai;

use crate::core::io::{Message, ModelOutput};

pub trait Model {
    fn respond(&mut self, history: &[Message]) -> ModelOutput;
}
