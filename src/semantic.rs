use crate::ast::{Program, Stmt, Expr};
use crate::error::{DriftError, DriftResult};
use std::collections::HashSet;

pub struct SemanticAnalyzer {
    variables: HashSet<String>,
    functions: HashSet<String>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        SemanticAnalyzer {
            variables: HashSet::new(),
            functions: HashSet::new(),
        }
    }

    pub fn analyze(&mut self, program: &Program) -> DriftResult<()> {
        // Add built-in functions
        self.functions.insert("abs".to_string());
        self.functions.insert("min".to_string());
        self.functions.insert("max".to_string());
        
        // User-defined functions
        for (name, _, _) in &program.functions {
            self.functions.insert(name.clone());
        }
        
        // Analyze task body
        for stmt in &program.task_body {
            self.analyze_stmt(stmt)?;
        }
        Ok(())
    }

    fn analyze_stmt(&mut self, stmt: &Stmt) -> DriftResult<()> {
        match stmt {
            Stmt::Let { name, expr } => {
                self.analyze_expr(expr)?;
                self.variables.insert(name.clone());
            }
            Stmt::Assign { name, expr } => {
                if !self.variables.contains(name) {
                    return Err(DriftError::SemanticError(format!("Variable '{}' not declared", name)));
                }
                self.analyze_expr(expr)?;
            }
            Stmt::Return { expr } => {
                if let Some(e) = expr {
                    self.analyze_expr(e)?;
                }
            }
            Stmt::Function { .. } => {
                // Functions are top-level, already processed
            }
            Stmt::If { cond, then_branch, else_branch } => {
                self.analyze_expr(cond)?;
                for stmt in then_branch {
                    self.analyze_stmt(stmt)?;
                }
                if let Some(else_branch) = else_branch {
                    for stmt in else_branch {
                        self.analyze_stmt(stmt)?;
                    }
                }
            }
            Stmt::While { cond, body } => {
                self.analyze_expr(cond)?;
                for stmt in body {
                    self.analyze_stmt(stmt)?;
                }
            }
            Stmt::Print { expr } => {
                self.analyze_expr(expr)?;
            }
        }
        Ok(())
    }

    fn analyze_expr(&self, expr: &Expr) -> DriftResult<()> {
        match expr {
            Expr::Literal(_) => {}
            Expr::Variable(name) => {
                if !self.variables.contains(name) {
                    return Err(DriftError::SemanticError(format!("Variable '{}' not declared", name)));
                }
            }
            Expr::Call { name, args } => {
                if !self.functions.contains(name) {
                    return Err(DriftError::SemanticError(format!("Function '{}' not defined", name)));
                }
                for arg in args {
                    self.analyze_expr(arg)?;
                }
            }
            Expr::Binary { left, right, .. } => {
                self.analyze_expr(left)?;
                self.analyze_expr(right)?;
            }
            Expr::Unary { expr, .. } => {
                self.analyze_expr(expr)?;
            }
        }
        Ok(())
    }
}