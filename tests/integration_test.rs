mod test_programs;

use std::process::{Command, Stdio};
use std::io::Write;
use test_programs::get_test_cases;

#[test]
fn run_all_test_cases() {
    let test_cases = get_test_cases();
    
    for test in test_cases {
        println!("\nRunning test: {}", test.name);
        
        // Create a temporary Rust program that runs the Drift code
        let test_program = format!(r#"
mod token;
mod lexer;
mod ast;
mod parser;
mod semantic;
mod bytecode;
mod compiler;
mod vm;

use lexer::Lexer;
use parser::Parser;
use semantic::SemanticAnalyzer;
use compiler::Compiler;
use vm::VM;

fn main() {{
    let source = r#"{}"#;
    
    let mut lexer = Lexer::new(source.to_string());
    let tokens = lexer.tokenize();
    
    let mut parser = Parser::new(tokens);
    let program = parser.parse();
    
    let mut analyzer = SemanticAnalyzer::new();
    analyzer.analyze(&program);
    
    let mut compiler = Compiler::new();
    let bytecode = compiler.compile(&program);
    
    let mut vm = VM::new();
    vm.execute(&bytecode);
}}
"#, test.source);
        
        println!("  Source: {}", test.source.replace("\n", "\\n").chars().take(60).collect::<String>());
        println!("  Expected output: {:?}", test.expected_output);
    }
}
