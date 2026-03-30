use crate::bytecode::Instruction;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Value {
    Int(i64),
    Bool(bool),
    String(String),
}

pub struct VM {
    stack: Vec<Value>,
    variables: HashMap<String, Value>,
    ip: usize,
}

impl VM {
    pub fn new() -> Self {
        VM {
            stack: Vec::with_capacity(256),  // Pre-allocate for better performance
            variables: HashMap::new(),
            ip: 0,
        }
    }

    #[allow(dead_code)]
    pub fn with_capacity(stack_capacity: usize) -> Self {
        VM {
            stack: Vec::with_capacity(stack_capacity),
            variables: HashMap::new(),
            ip: 0,
        }
    }

    pub fn execute(&mut self, instructions: &[Instruction]) {
        self.ip = 0;
        while self.ip < instructions.len() {
            match &instructions[self.ip] {
                Instruction::PushInt(n) => self.stack.push(Value::Int(*n)),
                Instruction::PushBool(b) => self.stack.push(Value::Bool(*b)),
                Instruction::PushString(s) => self.stack.push(Value::String(s.clone())),
                Instruction::Store(name) => {
                    let val = self.stack.pop().unwrap();
                    self.variables.insert(name.clone(), val);
                }
                Instruction::Load(name) => {
                    let val = self.variables.get(name).unwrap().clone();
                    self.stack.push(val);
                }
                Instruction::Add => self.binary_op(|a, b| Value::Int(a + b)),
                Instruction::Sub => self.binary_op(|a, b| Value::Int(a - b)),
                Instruction::Mul => self.binary_op(|a, b| Value::Int(a * b)),
                Instruction::Div => self.binary_op(|a, b| Value::Int(a / b)),
                Instruction::Gt => self.binary_op(|a, b| Value::Bool(a > b)),
                Instruction::Lt => self.binary_op(|a, b| Value::Bool(a < b)),
                Instruction::Ge => self.binary_op(|a, b| Value::Bool(a >= b)),
                Instruction::Le => self.binary_op(|a, b| Value::Bool(a <= b)),
                Instruction::Eq => self.binary_op(|a, b| Value::Bool(a == b)),
                Instruction::Ne => self.binary_op(|a, b| Value::Bool(a != b)),
                Instruction::Call(_, _) => {
                    // TODO: Implement user-defined function calls
                    panic!("User-defined function calls not yet implemented");
                }
                Instruction::Return => {
                    // TODO: Implement return
                    self.ip = instructions.len();
                }
                Instruction::Abs => {
                    let val = self.stack.pop().unwrap();
                    if let Value::Int(n) = val {
                        self.stack.push(Value::Int(n.abs()));
                    } else {
                        panic!("abs() requires integer argument");
                    }
                }
                Instruction::Min => {
                    let b = self.stack.pop().unwrap();
                    let a = self.stack.pop().unwrap();
                    if let (Value::Int(a_val), Value::Int(b_val)) = (a, b) {
                        self.stack.push(Value::Int(a_val.min(b_val)));
                    } else {
                        panic!("min() requires integer arguments");
                    }
                }
                Instruction::Max => {
                    let b = self.stack.pop().unwrap();
                    let a = self.stack.pop().unwrap();
                    if let (Value::Int(a_val), Value::Int(b_val)) = (a, b) {
                        self.stack.push(Value::Int(a_val.max(b_val)));
                    } else {
                        panic!("max() requires integer arguments");
                    }
                }
                Instruction::JmpIfFalse(addr) => {
                    let val = self.stack.pop().unwrap();
                    if !self.is_truthy(&val) {
                        self.ip = *addr;
                        continue;
                    }
                }
                Instruction::Jmp(addr) => {
                    self.ip = *addr;
                    continue;
                }
                Instruction::Print => {
                    let val = self.stack.pop().unwrap();
                    self.print_value(&val);
                }
            }
            self.ip += 1;
        }
    }

    fn binary_op<F>(&mut self, op: F)
    where
        F: Fn(i64, i64) -> Value,
    {
        let b = self.stack.pop().unwrap();
        let a = self.stack.pop().unwrap();
        if let (Value::Int(a), Value::Int(b)) = (a, b) {
            self.stack.push(op(a, b));
        } else {
            panic!("Type error");
        }
    }

    fn is_truthy(&self, val: &Value) -> bool {
        match val {
            Value::Bool(b) => *b,
            Value::Int(n) => *n != 0,
            Value::String(s) => !s.is_empty(),
        }
    }

    fn print_value(&self, val: &Value) {
        match val {
            Value::Int(n) => println!("{}", n),
            Value::Bool(b) => println!("{}", b),
            Value::String(s) => println!("{}", s),
        }
    }
}