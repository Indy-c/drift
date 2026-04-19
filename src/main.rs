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

use std::env;
use std::fs;
use std::process;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        process::exit(1);
    }

    match args[1].as_str() {
        "--help" | "-h" => {
            print_usage();
            process::exit(0);
        }
        "--version" | "-v" => {
            println!("drift {}", VERSION);
            process::exit(0);
        }
        "compile" => cmd_compile(&args[2..]),
        "run" => cmd_run(&args[2..]),
        path if path.ends_with(".drf") => {
            // Shorthand: `drift program.drf` compiles and runs in one step
            compile_and_run(path);
        }
        path if path.ends_with(".drfc") => {
            // Shorthand: `drift program.drfc` runs a compiled bytecode file
            run_bytecode_file(path);
        }
        other => {
            eprintln!("Error: Unknown command or unsupported file: '{}'", other);
            eprintln!("Run 'drift --help' for usage information.");
            process::exit(1);
        }
    }
}

fn print_usage() {
    println!("Drift Compiler v{}", VERSION);
    println!();
    println!("Usage:");
    println!("  drift <file.drf>              Compile and run a Drift program");
    println!("  drift compile <file.drf>      Compile to bytecode (.drfc)");
    println!("  drift run <file.drfc>         Run a compiled bytecode file");
    println!();
    println!("Options:");
    println!("  -o <output>                   Output path for compile (default: <input>.drfc)");
    println!("  -h, --help                    Print this help message");
    println!("  -v, --version                 Print version");
    println!();
    println!("Examples:");
    println!("  drift program.drf             Compile and run in one step");
    println!("  drift compile program.drf     Produces program.drfc");
    println!("  drift compile program.drf -o out.drfc");
    println!("  drift run program.drfc        Execute compiled bytecode");
}

// ── Subcommands ─────────────────────────────────────────────────────

fn cmd_compile(args: &[String]) {
    if args.is_empty() {
        eprintln!("Error: Missing input file.");
        eprintln!("Usage: drift compile <file.drf> [-o output.drfc]");
        process::exit(1);
    }

    let input = &args[0];
    if !input.ends_with(".drf") {
        eprintln!("Error: Expected a .drf source file, got '{}'", input);
        process::exit(1);
    }

    // Parse optional -o flag
    let output = parse_output_flag(args).unwrap_or_else(|| {
        input.strip_suffix(".drf").unwrap().to_string() + ".drfc"
    });

    let source = read_source_file(input);
    let bytecode_data = compile_source(&source);
    let binary = bytecode::serialize(&bytecode_data);

    match fs::write(&output, &binary) {
        Ok(_) => {
            println!(
                "Compiled {} -> {} ({} instructions, {} bytes)",
                input,
                output,
                bytecode_data.len(),
                binary.len()
            );
        }
        Err(e) => {
            eprintln!("Error: Could not write '{}': {}", output, e);
            process::exit(1);
        }
    }
}

fn cmd_run(args: &[String]) {
    if args.is_empty() {
        eprintln!("Error: Missing input file.");
        eprintln!("Usage: drift run <file.drfc>");
        process::exit(1);
    }

    let input = &args[0];
    if !input.ends_with(".drfc") {
        eprintln!("Error: Expected a .drfc bytecode file, got '{}'", input);
        eprintln!("Hint: Use 'drift compile {}' first to produce a .drfc file.", input);
        process::exit(1);
    }

    run_bytecode_file(input);
}

// ── Pipeline functions ──────────────────────────────────────────────

/// Read source from a .drf file.
fn read_source_file(path: &str) -> String {
    match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(e) => {
            eprintln!("Error: Could not read '{}': {}", path, e);
            process::exit(1);
        }
    }
}

/// Run the full front-end pipeline: lex -> parse -> analyze -> compile.
/// Returns the bytecode instruction list.
fn compile_source(source: &str) -> Vec<bytecode::Instruction> {
    let mut lexer = Lexer::new(source.to_string());
    let tokens = lexer.tokenize();

    let mut parser = Parser::new(tokens);
    let program = parser.parse();

    let mut analyzer = SemanticAnalyzer::new();
    if let Err(e) = analyzer.analyze(&program) {
        eprintln!("Error: {}", e);
        process::exit(1);
    }

    let mut compiler = Compiler::new();
    compiler.compile(&program)
}

/// Load and execute a .drfc bytecode file.
fn run_bytecode_file(path: &str) {
    let data = match fs::read(path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Error: Could not read '{}': {}", path, e);
            process::exit(1);
        }
    };

    let instructions = match bytecode::deserialize(&data) {
        Ok(instrs) => instrs,
        Err(e) => {
            eprintln!("Error: Invalid bytecode file '{}': {}", path, e);
            process::exit(1);
        }
    };

    let mut vm = VM::new();
    vm.execute(&instructions);
}

/// Compile and immediately run (shorthand for `drift program.drf`).
fn compile_and_run(path: &str) {
    let source = read_source_file(path);
    let bytecode_data = compile_source(&source);
    let mut vm = VM::new();
    vm.execute(&bytecode_data);
}

/// Parse `-o <output>` from the argument list.
fn parse_output_flag(args: &[String]) -> Option<String> {
    for i in 0..args.len() {
        if args[i] == "-o" {
            if i + 1 < args.len() {
                return Some(args[i + 1].clone());
            } else {
                eprintln!("Error: -o flag requires an output path.");
                process::exit(1);
            }
        }
    }
    None
}
