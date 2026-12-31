#[derive(Debug, Clone)]
pub enum OpCode {
    PushChunk(String),
    SwapTop,
    JoinWithDelimiter(String),
    AssertNonEmpty,
    Halt,
}

pub struct CommandVm {
    stack: Vec<String>,
    pc: usize,
    halted: bool,
}

impl CommandVm {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            pc: 0,
            halted: false,
        }
    }

    pub fn execute(&mut self, program: &[OpCode]) -> Result<String, String> {
        while !self.halted && self.pc < program.len() {
            let op = program[self.pc].clone();
            self.pc += 1;

            match op {
                OpCode::PushChunk(chunk) => self.stack.push(chunk),
                OpCode::SwapTop => {
                    let len = self.stack.len();
                    if len < 2 {
                        return Err("Stack underflow on SwapTop".into());
                    }
                    self.stack.swap(len - 1, len - 2);
                }
                OpCode::JoinWithDelimiter(delim) => {
                    let joined = self.stack.join(&delim);
                    self.stack.clear();
                    self.stack.push(joined);
                }
                OpCode::AssertNonEmpty => {
                    if self.stack.last().map(|s| s.is_empty()).unwrap_or(true) {
                        return Err("Empty top of stack".into());
                    }
                }
                OpCode::Halt => self.halted = true,
            }
        }

        self.stack
            .pop()
            .ok_or_else(|| "VM terminated with no result on stack".into())
    }
}