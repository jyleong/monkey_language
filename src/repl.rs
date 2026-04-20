use std::io::{self, Write};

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

        loop {
            let token = lexer.next_token();
            if token == Token::Eof { break; }
            writeln!(stdout, "{:?}", token)?;
        }
    }
    Ok(())
}
