use std::io::{self, Write};
use crate::parser::*;
use crate::lexer::Lexer;
use crate::token::Token;
use crate::data_store::*;
use std::rc::Rc;

const MONKEY_FACE: &str = r#"            __,__
   .--.  .-"     "-.  .--.
  / .. \/  .-. .-.  \/ .. \
 | |  '|  /   Y   \  |'  | |
 | \   \  \ 0 | 0 /  /   / |
  \ '- ,\.-"""""""-./, -' /
   ''-' /_   ^ ^   _\ '-''
       |  \._   _./  |
       \   \ '~' /   /
        '._ '-=-' _.'
           '-----'
"#;


pub fn start_repl() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    let db: Datastore = Rc::new(Default::default());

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
            Err(errors) => {
                    eprintln!("{}", MONKEY_FACE);
                    for e in errors {
                        eprintln!("{}", e);
                    }
                }
        }
    }
    Ok(())
}
