use std::io::{self, Write};
use crate::parser::*;
use crate::lexer::Lexer;
use crate::token::Token;

pub fn start_repl() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        write!(stdout, ">> ")?;
        stdout.flush()?;

        let mut input = String::new();
        let bytes_read = stdin.read_line(&mut input)?;

        if bytes_read == 0 {
            break;
        }

        let mut lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer);

        let program = parser.parse_program();
        match program {
            Ok(prog) => println!("{:#?}", prog),
            Err(e) => println!("Parser error: {:#?}", e),
        }
    }
    Ok(())
}
