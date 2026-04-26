use monkey_language::repl;

fn main() -> std::io::Result<()> {
    println!("This is the Monkey interpreter written in Rust!");
    println!("Type Monkey code below.");

    repl::start_repl()
}
