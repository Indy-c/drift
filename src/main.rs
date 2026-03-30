mod token;
mod lexer;
mod ast;
mod parser;
mod semantic;
mod bytecode;
mod compiler;
mod vm;
mod error;

use lexer::Lexer;
use parser::Parser;
use semantic::SemanticAnalyzer;
use compiler::Compiler;
use vm::VM;

fn main() {
    println!("=== Drift Compiler Test Suite ===\n");
    
    // Test 1: Deployment Retry System
    test_deployment_retries();
    
    // Test 2: Temperature Check
    test_temperature_logic();
    
    // Test 3: Countdown Timer
    test_countdown();
    
    // Test 4: Score Calculation
    test_score_calculation();
    
    println!("\n✓ All tests completed successfully!");
}

fn test_deployment_retries() {
    println!("Test 1: Deployment Retry System");
    let source = r#"task main {
  let retries = 3;
  let status = "starting";
  
  while retries > 0 {
    print "Attempt: ";
    print retries;
    retries = retries - 1;
  }
  
  if retries == 0 {
    print "Deployment complete!";
  }
}"#;
    run_drift_program(source);
}

fn test_temperature_logic() {
    println!("\nTest 2: Temperature Logic");
    let source = r#"task main {
  let temp = 25;
  
  if temp > 30 {
    print "Hot!";
  } else {
    if temp >= 20 {
      print "Comfortable";
    } else {
      print "Cold!";
    }
  }
  
  let min_temp = min(temp, 20);
  print "Min of temp and 20: ";
  print min_temp;
}"#;
    run_drift_program(source);
}

fn test_countdown() {
    println!("\nTest 3: Countdown Timer");
    let source = r#"task main {
  let count = 5;
  
  while count > 0 {
    print count;
    count = count - 1;
  }
  
  print "Blastoff!";
}"#;
    run_drift_program(source);
}

fn test_score_calculation() {
    println!("\nTest 4: Score Calculation with Built-in Functions");
    let source = r#"task main {
  let score1 = -50;
  let score2 = 75;
  let score3 = 40;
  
  let abs_score1 = abs(score1);
  print "Absolute score1: ";
  print abs_score1;
  
  let high_score = max(score2, score3);
  print "High score: ";
  print high_score;
  
  let low_score = min(score2, score3);
  print "Low score: ";
  print low_score;
  
  if high_score > low_score {
    print "Scores vary!";
  }
}"#;
    run_drift_program(source);
}

fn run_drift_program(source: &str) {
    let mut lexer = Lexer::new(source.to_string());
    let tokens = lexer.tokenize();

    let mut parser = Parser::new(tokens);
    let program = parser.parse();

    let mut analyzer = SemanticAnalyzer::new();
    match analyzer.analyze(&program) {
        Ok(_) => {},
        Err(e) => {
            eprintln!("ERROR: {}", e);
            return;
        }
    }

    let mut compiler = Compiler::new();
    let bytecode = compiler.compile(&program);

    let mut vm = VM::new();
    vm.execute(&bytecode);
}