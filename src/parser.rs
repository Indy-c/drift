use crate::token::Token;
use crate::ast::{Program, Stmt, Expr, Literal, BinOp, UnOp};

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, current: 0 }
    }

    pub fn parse(&mut self) -> Program {
        self.parse_program()
    }

    fn parse_program(&mut self) -> Program {
        let mut functions = Vec::new();
        
        // Parse all function declarations
        while self.check(&Token::Fn) {
            self.advance();
            let name = self.expect_identifier();
            self.expect(Token::LParen);
            let params = self.parse_params();
            self.expect(Token::RParen);
            self.expect(Token::LBrace);
            let body = self.parse_statements();
            self.expect(Token::RBrace);
            functions.push((name, params, body));
        }
        
        // Parse task declaration
        self.expect(Token::Task);
        let task_name = self.expect_identifier();
        self.expect(Token::LBrace);
        let task_body = self.parse_statements();
        self.expect(Token::RBrace);
        self.expect(Token::Eof);
        
        Program {
            functions,
            task_name,
            task_body,
        }
    }

    fn parse_params(&mut self) -> Vec<String> {
        let mut params = Vec::new();
        while !self.check(&Token::RParen) && !self.is_at_end() {
            params.push(self.expect_identifier());
            if !self.check(&Token::RParen) {
                self.expect(Token::Comma);
            }
        }
        params
    }

    fn parse_statements(&mut self) -> Vec<Stmt> {
        let mut stmts = Vec::new();
        while !self.check(&Token::RBrace) && !self.is_at_end() {
            stmts.push(self.parse_stmt());
        }
        stmts
    }

    fn parse_stmt(&mut self) -> Stmt {
        if self.match_token(&Token::Let) {
            let name = self.expect_identifier();
            self.expect(Token::Assign);
            let expr = self.parse_expr();
            self.expect(Token::Semicolon);
            Stmt::Let { name, expr }
        } else if self.match_token(&Token::Return) {
            let expr = if self.check(&Token::Semicolon) {
                None
            } else {
                Some(self.parse_expr())
            };
            self.expect(Token::Semicolon);
            Stmt::Return { expr }
        } else if let Some(Token::Identifier(_)) = self.peek() {
            if self.peek_next() == Token::Assign {
                let name = self.expect_identifier();
                self.expect(Token::Assign);
                let expr = self.parse_expr();
                self.expect(Token::Semicolon);
                Stmt::Assign { name, expr }
            } else {
                panic!("Unexpected statement");
            }
        } else if self.match_token(&Token::If) {
            let cond = self.parse_expr();
            self.expect(Token::LBrace);
            let then_branch = self.parse_statements();
            self.expect(Token::RBrace);
            let else_branch = if self.match_token(&Token::Else) {
                self.expect(Token::LBrace);
                let stmts = self.parse_statements();
                self.expect(Token::RBrace);
                Some(stmts)
            } else {
                None
            };
            Stmt::If { cond, then_branch, else_branch }
        } else if self.match_token(&Token::While) {
            let cond = self.parse_expr();
            self.expect(Token::LBrace);
            let body = self.parse_statements();
            self.expect(Token::RBrace);
            Stmt::While { cond, body }
        } else if self.match_token(&Token::Print) {
            let expr = self.parse_expr();
            self.expect(Token::Semicolon);
            Stmt::Print { expr }
        } else {
            panic!("Unexpected token");
        }
    }

    fn parse_expr(&mut self) -> Expr {
        let expr = self.parse_add();
        if self.match_token(&Token::Greater) {
            let right = self.parse_add();
            Expr::Binary { left: Box::new(expr), op: BinOp::Gt, right: Box::new(right) }
        } else if self.match_token(&Token::Less) {
            let right = self.parse_add();
            Expr::Binary { left: Box::new(expr), op: BinOp::Lt, right: Box::new(right) }
        } else if self.match_token(&Token::GreaterEqual) {
            let right = self.parse_add();
            Expr::Binary { left: Box::new(expr), op: BinOp::Ge, right: Box::new(right) }
        } else if self.match_token(&Token::LessEqual) {
            let right = self.parse_add();
            Expr::Binary { left: Box::new(expr), op: BinOp::Le, right: Box::new(right) }
        } else if self.match_token(&Token::Equal) {
            let right = self.parse_add();
            Expr::Binary { left: Box::new(expr), op: BinOp::Eq, right: Box::new(right) }
        } else if self.match_token(&Token::NotEqual) {
            let right = self.parse_add();
            Expr::Binary { left: Box::new(expr), op: BinOp::Ne, right: Box::new(right) }
        } else {
            expr
        }
    }

    fn parse_add(&mut self) -> Expr {
        let mut expr = self.parse_mul();
        while self.match_token(&Token::Plus) || self.match_token(&Token::Minus) {
            let op = if self.previous() == Token::Plus { BinOp::Add } else { BinOp::Sub };
            let right = self.parse_mul();
            expr = Expr::Binary { left: Box::new(expr), op, right: Box::new(right) };
        }
        expr
    }

    fn parse_mul(&mut self) -> Expr {
        let mut expr = self.parse_unary();
        while self.match_token(&Token::Star) || self.match_token(&Token::Slash) {
            let op = if self.previous() == Token::Star { BinOp::Mul } else { BinOp::Div };
            let right = self.parse_unary();
            expr = Expr::Binary { left: Box::new(expr), op, right: Box::new(right) };
        }
        expr
    }

    fn parse_unary(&mut self) -> Expr {
        if self.match_token(&Token::Minus) {
            let expr = self.parse_unary();
            Expr::Unary { op: UnOp::Neg, expr: Box::new(expr) }
        } else {
            self.parse_primary()
        }
    }

    fn parse_primary(&mut self) -> Expr {
        match self.peek().cloned() {
            Some(Token::Int(n)) => {
                self.advance();
                Expr::Literal(Literal::Int(n))
            }
            Some(Token::Bool(b)) => {
                self.advance();
                Expr::Literal(Literal::Bool(b))
            }
            Some(Token::String(s)) => {
                self.advance();
                Expr::Literal(Literal::String(s))
            }
            Some(Token::Identifier(id)) => {
                self.advance();
                // Check if this is a function call
                if self.check(&Token::LParen) {
                    self.advance();
                    let args = self.parse_args();
                    self.expect(Token::RParen);
                    Expr::Call { name: id, args }
                } else {
                    Expr::Variable(id)
                }
            }
            Some(Token::LParen) => {
                self.advance();
                let expr = self.parse_expr();
                self.expect(Token::RParen);
                expr
            }
            _ => panic!("Unexpected token in primary"),
        }
    }

    fn parse_args(&mut self) -> Vec<Expr> {
        let mut args = Vec::new();
        while !self.check(&Token::RParen) && !self.is_at_end() {
            args.push(self.parse_expr());
            if !self.check(&Token::RParen) {
                self.expect(Token::Comma);
            }
        }
        args
    }

    fn expect(&mut self, token: Token) {
        if self.peek() == Some(&token) {
            self.advance();
        } else {
            panic!("Expected {:?}", token);
        }
    }

    fn expect_identifier(&mut self) -> String {
        if let Some(Token::Identifier(id)) = self.peek().cloned() {
            self.advance();
            id
        } else {
            panic!("Expected identifier");
        }
    }

    fn match_token(&mut self, token: &Token) -> bool {
        if self.peek() == Some(token) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn check(&self, token: &Token) -> bool {
        self.peek() == Some(token)
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.current)
    }

    fn peek_next(&self) -> Token {
        self.tokens.get(self.current + 1).cloned().unwrap_or(Token::Eof)
    }

    fn previous(&self) -> Token {
        self.tokens.get(self.current - 1).cloned().unwrap_or(Token::Eof)
    }

    fn advance(&mut self) {
        self.current += 1;
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.tokens.len()
    }
}