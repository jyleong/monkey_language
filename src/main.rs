mod token;
mod ast;
mod parser;
mod lexer;
mod repl;

fn main() -> std::io::Result<()> {
    println!("This is the Monkey interpreter written in Rust!");
    println!("Type Monkey code below.");

    repl::start_repl()
}
