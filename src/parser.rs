use crate::token::Token;
use crate::lexer::Lexer;
use crate::ast::*;
use std::fmt;

pub struct Parser {
    lexer: Lexer,
    current_token: Token,
    peek_token: Token,
    errors: Vec<ParserError>,

}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Parser {
        let current_token = lexer.next_token();
        let peek_token = lexer.next_token();
        Parser {
            lexer,
            current_token,
            peek_token,
            errors: Vec::new(),
        }
    }

    fn next_token(&mut self) {
        self.current_token = self.peek_token.clone();
        self.peek_token = self.lexer.next_token();

    }

    fn parse_program(&mut self) -> Result<Program, ParserErrors> {
        Ok(vec![])
    }
}

pub type ParserErrors = Vec<ParserError>;

#[derive(Debug, Clone)]
pub struct ParserError(String);

impl fmt::Display for ParserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl ParserError {
    pub fn new(message: String) -> ParserError {
        ParserError(message)
    }
}

// start with simple tests
#[cfg(test)]
mod tests {
    use super::*;

    // Helper function to validate a let statement
    fn test_let_statement(stmt: &Statement, expected_name: &str) -> bool {
        match stmt {
            Statement::Let(Token::Ident(name), _) => {
                assert_eq!(name, expected_name, "identifier mismatch");
            }
            Statement::Let(tok, _) => {
                panic!("let name token is not an identifier: {:?}", tok);
            }
            _ => {
                panic!("statement is not let: {:?}", stmt);
            }
        }
        true
    }

    #[test]
    fn test_let_statements() {
        let input = r#"
let x = 5;
let y = 10;
let foobar = 838383;
"#;
        
        let lexer = Lexer::new(input.to_string());
        let mut parser = Parser::new(lexer);
        let program = parser.parse_program().expect("parse_program failed");
        
        assert_eq!(program.len(), 3, "program.statements does not contain 3 statements. got={}", program.len());
        
        let expected = ["x", "y", "foobar"];
        for (stmt, name) in program.iter().zip(expected.iter()) {
            test_let_statement(stmt, name);
        }
    }
}