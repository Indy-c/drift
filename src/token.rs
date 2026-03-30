#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Keywords
    Let,
    If,
    Else,
    While,
    Print,
    Task,
    Fn,
    Return,
    // Literals
    Int(i64),
    Bool(bool),
    String(String),
    Identifier(String),
    // Operators
    Assign, // =
    Plus,
    Minus,
    Star,
    Slash,
    Equal, // ==
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    // Punctuation
    LBrace, // {
    RBrace, // }
    LParen, // (
    RParen, // )
    Comma,  // ,
    Semicolon, // ;
    // EOF
    Eof,
}