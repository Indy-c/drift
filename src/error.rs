use std::fmt;

#[allow(dead_code)]
#[derive(Debug)]
pub enum DriftError {
    LexerError(String),
    ParserError(String),
    SemanticError(String),
    RuntimeError(String),
}

impl fmt::Display for DriftError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DriftError::LexerError(msg) => write!(f, "Lexer Error: {}", msg),
            DriftError::ParserError(msg) => write!(f, "Parser Error: {}", msg),
            DriftError::SemanticError(msg) => write!(f, "Semantic Error: {}", msg),
            DriftError::RuntimeError(msg) => write!(f, "Runtime Error: {}", msg),
        }
    }
}

impl std::error::Error for DriftError {}

pub type DriftResult<T> = Result<T, DriftError>;
