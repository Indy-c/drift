#[derive(Debug, Clone)]
pub enum Instruction {
    PushInt(i64),
    PushBool(bool),
    PushString(String),
    Store(String),
    Load(String),
    Add,
    Sub,
    Mul,
    Div,
    Gt,
    Lt,
    Ge,
    Le,
    Eq,
    Ne,
    #[allow(dead_code)]
    Call(String, usize), // function name, arg count
    #[allow(dead_code)]
    Return,
    // Built-in functions
    Abs,  // abs(n) -> n
    Min,  // min(a, b) -> c (requires 2 args on stack)
    Max,  // max(a, b) -> c (requires 2 args on stack)
    JmpIfFalse(usize),
    Jmp(usize),
    Print,
}