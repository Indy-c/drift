# Drift

Drift is a small workflow scripting language built for academic compiler development in Rust.

Its goal is to let users describe simple task flows, control flow, and runtime actions in a compact language, then compile that source code into custom bytecode executed by a Drift virtual machine.

## Features

- **Data Types:** Integers, booleans, and strings
- **Variables:** Declaration with `let`, assignment
- **Operators:**
  - Arithmetic: `+`, `-`, `*`, `/`
  - Comparison: `>`, `<`, `>=`, `<=`, `==`, `!=`
  - Unary: `-`
- **Control Flow:** `if`/`else`, `while` loops
- **Built-in Functions:** `abs()`, `min()`, `max()`
- **I/O:** `print` statement
- **Structure:** Single entry task with `task main { ... }`

## Example

```drift
task main {
  let retries = 3;

  while retries > 0 {
    print "deploying";
    retries = retries - 1;
  }

  if retries == 0 {
    print "done";
  }

  // Using built-in functions
  print abs(-42);
  print min(10, 5);
  print max(10, 5);
}
```

## Building

Ensure Rust is installed, then:

```bash
cargo build
```

## Running

```bash
cargo run
```

This will compile and run the example program.

## Testing

A comprehensive test suite is available in [TESTS.md](TESTS.md) covering:

- Arithmetic and comparison operations
- Variable declarations and assignments
- Control flow (if/else, while loops)
- Built-in functions
- Complex expressions
- String literals

All 14+ test cases pass successfully!

## Compiler Architecture

The Drift compiler implements a complete pipeline:

1. **Lexer** (`lexer.rs`) - Tokenizes source code
2. **Parser** (`parser.rs`) - Builds an Abstract Syntax Tree (AST)
3. **Semantic Analyzer** (`semantic.rs`) - Validates variable/function usage
4. **Compiler** (`compiler.rs`) - Generates bytecode
5. **VM** (`vm.rs`) - Executes bytecode instructions

## Future Enhancements

- User-defined functions with parameters and return values
- Arrays and array operations
- Enhanced error messages with line numbers
- Comments in source code
- For loops and break/continue statements
- String manipulation functions
- Type system improvements
