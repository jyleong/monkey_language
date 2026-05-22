# Monkey Language Interpreter

A Rust implementation of the [Monkey programming language](https://monkeylang.org/) interpreter, based on the book *Writing an Interpreter in Go* by Thorsten Ball.

## What is Monkey?

Monkey is a simple, expressive programming language with:

- Integer and boolean literals
- Variables and bindings (`let`)
- Prefix and infix expressions with full operator precedence
- Conditionals (`if`/`else`)
- First-class functions and closures
- Early `return` statements

## Features Implemented

| Component      | Description                                                              |
|----------------|--------------------------------------------------------------------------|
| **Lexer**      | Tokenizes source code into a stream of tokens                            |
| **Parser**     | Recursive descent parser with Pratt-style operator precedence climbing   |
| **AST**        | Full abstract syntax tree with all statement and expression types        |
| **Evaluator**  | Tree-walk interpreter with proper scoping and error handling             |
| **Closures**   | Functions capture their defining environment                             |
| **REPL**       | Interactive read-eval-print loop with persistent state                   |

## Example Monkey Code

```monkey
let x = 5;
let add = fn(a, b) { a + b; };
add(x, 10);
// => 15

let makeAdder = fn(n) { fn(x) { x + n; }; };
let addFive = makeAdder(5);
addFive(3);
// => 8

if (x > 3) { true } else { false }
// => true
```

## Requirements

- Rust toolchain `1.95.0` (see `rust-toolchain`)

If you use [rustup](https://rustup.rs/), the correct toolchain will be picked up automatically from the `rust-toolchain` file.

## Running

Start the interactive REPL:

```bash
cargo run
```

Run the tests:

```bash
cargo test
```

## Project Structure

```
src/
├── token.rs       # Token type definitions
├── lexer.rs       # Tokenizer
├── ast.rs         # Abstract Syntax Tree node types
├── parser.rs      # Recursive descent parser
├── object.rs      # Runtime value types (Integer, Boolean, Function, etc.)
├── data_store.rs  # Lexical scope / environment (symbol table)
├── evaluator.rs   # Tree-walk interpreter
├── repl.rs        # Interactive REPL
├── main.rs        # Entry point
└── lib.rs         # Module declarations
```
