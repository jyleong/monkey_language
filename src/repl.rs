use std::io::{self, Write};
use crate::parser::*;

use crate::data_store::Datastore;
use crate::evaluator::{eval};
use std::rc::Rc;
use std::cell::RefCell;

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

    let db = Rc::new(RefCell::new(Datastore::default()));

    loop {
        write!(stdout, ">> ")?;
        stdout.flush()?;

        let mut input = String::new();
        let bytes_read = stdin.read_line(&mut input)?;

        if bytes_read == 0 {
            break;
        }

        match parse(&input) {
            Ok(node) => match eval(node, &Rc::clone(&db)) {
                Ok(result) => println!("{}", result),
                Err(e) => eprintln!("Evaluation error: {}", e),
            },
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
