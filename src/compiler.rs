use crate::ast::{Program, Stmt, Expr, Literal, BinOp, UnOp};
use crate::bytecode::Instruction;
use std::collections::HashMap;

pub struct Compiler {
    instructions: Vec<Instruction>,
    labels: HashMap<usize, usize>,
    backpatch: Vec<(usize, usize)>,
    label_counter: usize,
}

impl Compiler {
    pub fn new() -> Self {
        Compiler {
            instructions: Vec::new(),
            labels: HashMap::new(),
            backpatch: Vec::new(),
            label_counter: 0,
        }
    }

    pub fn compile(&mut self, program: &Program) -> Vec<Instruction> {
        // Skip function definitions for now - they'll be handled at runtime
        for stmt in &program.task_body {
            self.compile_stmt(stmt);
        }
        self.backpatch_labels();
        self.instructions.clone()
    }

    fn compile_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let { name, expr } => {
                self.compile_expr(expr);
                self.instructions.push(Instruction::Store(name.clone()));
            }
            Stmt::Assign { name, expr } => {
                self.compile_expr(expr);
                self.instructions.push(Instruction::Store(name.clone()));
            }
            Stmt::Return { expr } => {
                if let Some(e) = expr {
                    self.compile_expr(e);
                }
                self.instructions.push(Instruction::Return);
            }
            Stmt::Function { .. } => {
                // Functions are handled at runtime, skip for now
            }
            Stmt::If { cond, then_branch, else_branch } => {
                self.compile_expr(cond);
                let else_label = self.new_label();
                self.instructions.push(Instruction::JmpIfFalse(0));
                self.backpatch.push((self.instructions.len() - 1, else_label));
                self.compile_stmts(then_branch);
                let end_label = self.new_label();
                self.instructions.push(Instruction::Jmp(0));
                self.backpatch.push((self.instructions.len() - 1, end_label));
                self.set_label(else_label);
                if let Some(else_stmts) = else_branch {
                    self.compile_stmts(else_stmts);
                }
                self.set_label(end_label);
            }
            Stmt::While { cond, body } => {
                let start_label = self.new_label();
                self.set_label(start_label);
                self.compile_expr(cond);
                let end_label = self.new_label();
                self.instructions.push(Instruction::JmpIfFalse(0));
                self.backpatch.push((self.instructions.len() - 1, end_label));
                self.compile_stmts(body);
                self.instructions.push(Instruction::Jmp(0));
                self.backpatch.push((self.instructions.len() - 1, start_label));
                self.set_label(end_label);
            }
            Stmt::Print { expr } => {
                self.compile_expr(expr);
                self.instructions.push(Instruction::Print);
            }
        }
    }

    fn compile_stmts(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            self.compile_stmt(stmt);
        }
    }

    fn compile_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(n) => self.instructions.push(Instruction::PushInt(*n)),
                Literal::Bool(b) => self.instructions.push(Instruction::PushBool(*b)),
                Literal::String(s) => self.instructions.push(Instruction::PushString(s.clone())),
            },
            Expr::Variable(name) => self.instructions.push(Instruction::Load(name.clone())),
            Expr::Call { name, args } => {
                for arg in args {
                    self.compile_expr(arg);
                }
                match name.as_str() {
                    "abs" => self.instructions.push(Instruction::Abs),
                    "min" => self.instructions.push(Instruction::Min),
                    "max" => self.instructions.push(Instruction::Max),
                    _ => self.instructions.push(Instruction::Call(name.clone(), args.len())),
                }
            }
            Expr::Binary { left, op, right } => {
                self.compile_expr(left);
                self.compile_expr(right);
                match op {
                    BinOp::Add => self.instructions.push(Instruction::Add),
                    BinOp::Sub => self.instructions.push(Instruction::Sub),
                    BinOp::Mul => self.instructions.push(Instruction::Mul),
                    BinOp::Div => self.instructions.push(Instruction::Div),
                    BinOp::Gt => self.instructions.push(Instruction::Gt),
                    BinOp::Lt => self.instructions.push(Instruction::Lt),
                    BinOp::Ge => self.instructions.push(Instruction::Ge),
                    BinOp::Le => self.instructions.push(Instruction::Le),
                    BinOp::Eq => self.instructions.push(Instruction::Eq),
                    BinOp::Ne => self.instructions.push(Instruction::Ne),
                }
            }
            Expr::Unary { op, expr } => {
                self.compile_expr(expr);
                match op {
                    UnOp::Neg => {
                        self.instructions.push(Instruction::PushInt(-1));
                        self.instructions.push(Instruction::Mul);
                    }
                }
            }
        }
    }

    fn new_label(&mut self) -> usize {
        let label = self.label_counter;
        self.label_counter += 1;
        label
    }

    fn set_label(&mut self, label: usize) {
        self.labels.insert(label, self.instructions.len());
    }

    fn backpatch_labels(&mut self) {
        for (index, label) in &self.backpatch {
            let addr = self.labels[label];
            match &mut self.instructions[*index] {
                Instruction::JmpIfFalse(ref mut a) => *a = addr,
                Instruction::Jmp(ref mut a) => *a = addr,
                _ => panic!("Backpatch error"),
            }
        }
    }
}