#[derive(Debug)]
pub enum Stmt {
    Let { name: String, expr: Expr },
    Assign { name: String, expr: Expr },
    If { cond: Expr, then_branch: Vec<Stmt>, else_branch: Option<Vec<Stmt>> },
    While { cond: Expr, body: Vec<Stmt> },
    Print { expr: Expr },
    #[allow(dead_code)]
     Return { expr: Option<Expr> },
    #[allow(dead_code)]
    Function { name: String, params: Vec<String>, body: Vec<Stmt> },
}

#[derive(Debug)]
pub enum Expr {
    Literal(Literal),
    Variable(String),
    Binary { left: Box<Expr>, op: BinOp, right: Box<Expr> },
    Unary { op: UnOp, expr: Box<Expr> },
    Call { name: String, args: Vec<Expr> },
}

#[derive(Debug)]
pub enum Literal {
    Int(i64),
    Bool(bool),
    String(String),
}

#[derive(Debug)]
pub enum BinOp {
    Add, Sub, Mul, Div,
    Eq, Ne, Lt, Le, Gt, Ge,
}

#[derive(Debug)]
pub enum UnOp {
    Neg,
}

#[derive(Debug)]
pub struct Program {
    pub functions: Vec<(String, Vec<String>, Vec<Stmt>)>, // (name, params, body)
    #[allow(dead_code)]
    pub task_name: String,
    pub task_body: Vec<Stmt>,
}