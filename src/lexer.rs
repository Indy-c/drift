use crate::token::Token;

pub struct Lexer {
    source: Vec<char>,
    position: usize,
}

impl Lexer {
    pub fn new(source: String) -> Self {
        Lexer {
            source: source.chars().collect(),
            position: 0,
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        while self.position < self.source.len() {
            match self.current_char() {
                ' ' | '\t' | '\n' | '\r' => self.advance(),
                '0'..='9' => tokens.push(self.number()),
                '"' => tokens.push(self.string()),
                'a'..='z' | 'A'..='Z' | '_' => tokens.push(self.identifier()),
                '+' => { self.advance(); tokens.push(Token::Plus); },
                '-' => { self.advance(); tokens.push(Token::Minus); },
                '*' => { self.advance(); tokens.push(Token::Star); },
                '/' => { self.advance(); tokens.push(Token::Slash); },
                '=' => {
                    self.advance();
                    if self.current_char() == '=' {
                        self.advance();
                        tokens.push(Token::Equal);
                    } else {
                        tokens.push(Token::Assign);
                    }
                },
                '!' => {
                    self.advance();
                    if self.current_char() == '=' {
                        self.advance();
                        tokens.push(Token::NotEqual);
                    } else {
                        // Error, but for now ignore
                    }
                },
                '<' => {
                    self.advance();
                    if self.current_char() == '=' {
                        self.advance();
                        tokens.push(Token::LessEqual);
                    } else {
                        tokens.push(Token::Less);
                    }
                },
                '>' => {
                    self.advance();
                    if self.current_char() == '=' {
                        self.advance();
                        tokens.push(Token::GreaterEqual);
                    } else {
                        tokens.push(Token::Greater);
                    }
                },
                '{' => { self.advance(); tokens.push(Token::LBrace); },
                '}' => { self.advance(); tokens.push(Token::RBrace); },
                '(' => { self.advance(); tokens.push(Token::LParen); },
                ')' => { self.advance(); tokens.push(Token::RParen); },
                ',' => { self.advance(); tokens.push(Token::Comma); },
                ';' => { self.advance(); tokens.push(Token::Semicolon); },
                _ => self.advance(), // Skip unknown
            }
        }
        tokens.push(Token::Eof);
        tokens
    }

    fn current_char(&self) -> char {
        if self.position < self.source.len() {
            self.source[self.position]
        } else {
            '\0'
        }
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    fn number(&mut self) -> Token {
        let start = self.position;
        while self.current_char().is_digit(10) {
            self.advance();
        }
        let num_str: String = self.source[start..self.position].iter().collect();
        Token::Int(num_str.parse().unwrap())
    }

    fn string(&mut self) -> Token {
        self.advance(); // Skip opening "
        let start = self.position;
        while self.current_char() != '"' && self.current_char() != '\0' {
            self.advance();
        }
        let str_val: String = self.source[start..self.position].iter().collect();
        self.advance(); // Skip closing "
        Token::String(str_val)
    }

    fn identifier(&mut self) -> Token {
        let start = self.position;
        while self.current_char().is_alphanumeric() || self.current_char() == '_' {
            self.advance();
        }
        let id: String = self.source[start..self.position].iter().collect();
        match id.as_str() {
            "let" => Token::Let,
            "if" => Token::If,
            "else" => Token::Else,
            "while" => Token::While,
            "print" => Token::Print,
            "task" => Token::Task,
            "fn" => Token::Fn,
            "return" => Token::Return,
            "true" => Token::Bool(true),
            "false" => Token::Bool(false),
            _ => Token::Identifier(id),
        }
    }
}