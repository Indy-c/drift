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

// Opcodes for binary serialization
const OP_PUSH_INT: u8 = 0x01;
const OP_PUSH_BOOL: u8 = 0x02;
const OP_PUSH_STRING: u8 = 0x03;
const OP_STORE: u8 = 0x04;
const OP_LOAD: u8 = 0x05;
const OP_ADD: u8 = 0x10;
const OP_SUB: u8 = 0x11;
const OP_MUL: u8 = 0x12;
const OP_DIV: u8 = 0x13;
const OP_GT: u8 = 0x20;
const OP_LT: u8 = 0x21;
const OP_GE: u8 = 0x22;
const OP_LE: u8 = 0x23;
const OP_EQ: u8 = 0x24;
const OP_NE: u8 = 0x25;
const OP_CALL: u8 = 0x30;
const OP_RETURN: u8 = 0x31;
const OP_ABS: u8 = 0x40;
const OP_MIN: u8 = 0x41;
const OP_MAX: u8 = 0x42;
const OP_JMP_IF_FALSE: u8 = 0x50;
const OP_JMP: u8 = 0x51;
const OP_PRINT: u8 = 0x60;

pub const MAGIC: &[u8; 4] = b"DRFC";
pub const FORMAT_VERSION: u8 = 1;

/// Serialize a list of instructions into the binary .drfc format.
pub fn serialize(instructions: &[Instruction]) -> Vec<u8> {
    let mut buf = Vec::new();

    // Header
    buf.extend_from_slice(MAGIC);
    buf.push(FORMAT_VERSION);
    buf.extend_from_slice(&(instructions.len() as u32).to_le_bytes());

    // Instructions
    for instr in instructions {
        match instr {
            Instruction::PushInt(n) => {
                buf.push(OP_PUSH_INT);
                buf.extend_from_slice(&n.to_le_bytes());
            }
            Instruction::PushBool(b) => {
                buf.push(OP_PUSH_BOOL);
                buf.push(if *b { 1 } else { 0 });
            }
            Instruction::PushString(s) => {
                buf.push(OP_PUSH_STRING);
                let bytes = s.as_bytes();
                buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
                buf.extend_from_slice(bytes);
            }
            Instruction::Store(name) => {
                buf.push(OP_STORE);
                let bytes = name.as_bytes();
                buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
                buf.extend_from_slice(bytes);
            }
            Instruction::Load(name) => {
                buf.push(OP_LOAD);
                let bytes = name.as_bytes();
                buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
                buf.extend_from_slice(bytes);
            }
            Instruction::Add => buf.push(OP_ADD),
            Instruction::Sub => buf.push(OP_SUB),
            Instruction::Mul => buf.push(OP_MUL),
            Instruction::Div => buf.push(OP_DIV),
            Instruction::Gt => buf.push(OP_GT),
            Instruction::Lt => buf.push(OP_LT),
            Instruction::Ge => buf.push(OP_GE),
            Instruction::Le => buf.push(OP_LE),
            Instruction::Eq => buf.push(OP_EQ),
            Instruction::Ne => buf.push(OP_NE),
            Instruction::Call(name, argc) => {
                buf.push(OP_CALL);
                let bytes = name.as_bytes();
                buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
                buf.extend_from_slice(bytes);
                buf.extend_from_slice(&(*argc as u32).to_le_bytes());
            }
            Instruction::Return => buf.push(OP_RETURN),
            Instruction::Abs => buf.push(OP_ABS),
            Instruction::Min => buf.push(OP_MIN),
            Instruction::Max => buf.push(OP_MAX),
            Instruction::JmpIfFalse(addr) => {
                buf.push(OP_JMP_IF_FALSE);
                buf.extend_from_slice(&(*addr as u32).to_le_bytes());
            }
            Instruction::Jmp(addr) => {
                buf.push(OP_JMP);
                buf.extend_from_slice(&(*addr as u32).to_le_bytes());
            }
            Instruction::Print => buf.push(OP_PRINT),
        }
    }

    buf
}

/// Deserialize a .drfc binary back into a list of instructions.
pub fn deserialize(data: &[u8]) -> Result<Vec<Instruction>, String> {
    let mut pos = 0;

    // Validate header
    if data.len() < 9 {
        return Err("Invalid bytecode file: too short".to_string());
    }
    if &data[0..4] != MAGIC {
        return Err("Invalid bytecode file: bad magic bytes (expected DRFC)".to_string());
    }
    pos += 4;

    let version = data[pos];
    if version != FORMAT_VERSION {
        return Err(format!(
            "Unsupported bytecode version: {} (expected {})",
            version, FORMAT_VERSION
        ));
    }
    pos += 1;

    let instr_count = read_u32(data, &mut pos)? as usize;
    let mut instructions = Vec::with_capacity(instr_count);

    for _ in 0..instr_count {
        if pos >= data.len() {
            return Err("Unexpected end of bytecode".to_string());
        }
        let opcode = data[pos];
        pos += 1;

        let instr = match opcode {
            OP_PUSH_INT => {
                let n = read_i64(data, &mut pos)?;
                Instruction::PushInt(n)
            }
            OP_PUSH_BOOL => {
                if pos >= data.len() {
                    return Err("Unexpected end of bytecode reading bool".to_string());
                }
                let b = data[pos] != 0;
                pos += 1;
                Instruction::PushBool(b)
            }
            OP_PUSH_STRING => {
                let s = read_string(data, &mut pos)?;
                Instruction::PushString(s)
            }
            OP_STORE => {
                let name = read_string(data, &mut pos)?;
                Instruction::Store(name)
            }
            OP_LOAD => {
                let name = read_string(data, &mut pos)?;
                Instruction::Load(name)
            }
            OP_ADD => Instruction::Add,
            OP_SUB => Instruction::Sub,
            OP_MUL => Instruction::Mul,
            OP_DIV => Instruction::Div,
            OP_GT => Instruction::Gt,
            OP_LT => Instruction::Lt,
            OP_GE => Instruction::Ge,
            OP_LE => Instruction::Le,
            OP_EQ => Instruction::Eq,
            OP_NE => Instruction::Ne,
            OP_CALL => {
                let name = read_string(data, &mut pos)?;
                let argc = read_u32(data, &mut pos)? as usize;
                Instruction::Call(name, argc)
            }
            OP_RETURN => Instruction::Return,
            OP_ABS => Instruction::Abs,
            OP_MIN => Instruction::Min,
            OP_MAX => Instruction::Max,
            OP_JMP_IF_FALSE => {
                let addr = read_u32(data, &mut pos)? as usize;
                Instruction::JmpIfFalse(addr)
            }
            OP_JMP => {
                let addr = read_u32(data, &mut pos)? as usize;
                Instruction::Jmp(addr)
            }
            OP_PRINT => Instruction::Print,
            _ => return Err(format!("Unknown opcode: 0x{:02x}", opcode)),
        };
        instructions.push(instr);
    }

    Ok(instructions)
}

fn read_u32(data: &[u8], pos: &mut usize) -> Result<u32, String> {
    if *pos + 4 > data.len() {
        return Err("Unexpected end of bytecode reading u32".to_string());
    }
    let bytes: [u8; 4] = data[*pos..*pos + 4]
        .try_into()
        .map_err(|_| "Failed to read u32".to_string())?;
    *pos += 4;
    Ok(u32::from_le_bytes(bytes))
}

fn read_i64(data: &[u8], pos: &mut usize) -> Result<i64, String> {
    if *pos + 8 > data.len() {
        return Err("Unexpected end of bytecode reading i64".to_string());
    }
    let bytes: [u8; 8] = data[*pos..*pos + 8]
        .try_into()
        .map_err(|_| "Failed to read i64".to_string())?;
    *pos += 8;
    Ok(i64::from_le_bytes(bytes))
}

fn read_string(data: &[u8], pos: &mut usize) -> Result<String, String> {
    let len = read_u32(data, pos)? as usize;
    if *pos + len > data.len() {
        return Err("Unexpected end of bytecode reading string".to_string());
    }
    let s = String::from_utf8(data[*pos..*pos + len].to_vec())
        .map_err(|_| "Invalid UTF-8 in bytecode string".to_string())?;
    *pos += len;
    Ok(s)
}
