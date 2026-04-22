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
        let mut program = Program::new();

        while !(self.current_token == Token::Eof) {
            match self.parse_statement() { // impl this
                Ok(statement) => program.push(statement),
                Err(err) => self.errors.push(err),
            }
            self.next_token();
        }

        if self.errors.is_empty() {
            Ok(program)
        } else {
            Err(self.errors.clone())
        }
    }

    fn parse_statement(&mut self) -> Result<Statement, ParserError> {
        match self.current_token {
            Token::Let => self.parse_let_statement(),
            Token::Return => self.parse_return_statement(),
            _ => Err(ParserError::new(format!("unexpected token: {:?}", self.current_token))),

        }
    }

    fn parse_let_statement(&mut self) -> Result<Statement, ParserError> {
        let ident = match &self.peek_token {
            Token::Ident(id) => id.clone(),
            t => {
                return Err(self.error_no_identifier(t));
            }
        };
        self.next_token();
        if !self.expect_peek(&Token::Assign) {
            return Err(self.error_expected_token(&Token::Assign));
        }
        self.next_token();

        let expr = Expression::Todo;

        // now get expression
        if self.peek_token_is(&Token::Semicolon) {
            self.next_token();
        }
        Ok(Statement::Let(Token::Ident(ident), expr))
    }

    fn parse_return_statement(&mut self) -> Result<Statement, ParserError> {
        self.next_token();

        let expr = Expression::Todo;

        if self.peek_token_is(&Token::Semicolon) {
            self.next_token();
        }
        Ok(Statement::Return(expr))

    }

    fn cur_token_is(&self, t: &Token) -> bool {
        self.current_token == *t
    }

    fn peek_token_is(&self, t: &Token) -> bool {
        self.peek_token == *t
    }

    fn expect_peek(&mut self, t: &Token) -> bool {
        if self.peek_token_is(t) {
            self.next_token();
            true
        } else {
            false
        }
    }

    fn error_no_identifier(&self, token: &Token) -> ParserError {
        ParserError::new(format!("expected next token to be IDENT, got {:?} instead", token.clone()))
    }

    fn error_expected_token(&self, expected: &Token) -> ParserError {
        ParserError::new(format!("expected next token to be {:?}, got {:?} instead", expected.clone(), self.peek_token.clone()))
    }

}

pub fn parse(input: &str) -> Result<Node, ParserErrors> {
    let lexer = Lexer::new(input.to_string());
    let mut parser = Parser::new(lexer);
    let program = parser.parse_program()?;
    Ok(Node::Program(program))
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

    // helper to run test with input and expected output
    fn run_test(test_case: &[(&str, &str)]) {
        for (input, expected) in test_case {
            match parse(input) {
                Ok(node) => assert_eq!(expected, &format!("{}", node)),
                Err(err) => panic!("parse error: {:#?}", err),
            }
        }
    }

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

    #[test]
    fn test_return_statements() {
        let input = r#"
        return 5;
return 10;
return 993322;
"#;
        let lexer = Lexer::new(input.to_string());
        let mut parser = Parser::new(lexer);
        let program = parser.parse_program().expect("parse_program failed");
        
        assert_eq!(program.len(), 3, "program.statements does not contain 3 statements. got={}", program.len());
        
        for stmt in program.iter() {
            match stmt {
                Statement::Return(_) => (),
                _ => panic!("statement is not return: {:?}", stmt),
            }
        }
    }

    // #[test]
    // fn test_let_statement() {
    //     let test_case = [
    //         ("let x = 5;", "let x = 5;"),
    //         ("let y = true;", "let y = true;"),
    //         ("let foobar = 124214;", "let foobar = 124214;"),
    //     ];

    //     run_test(&test_case);
    // }

    // #[test]
    // fn test_return_statement() {
    //     let test_case = [
    //         ("return 5;", "return 5;"),
    //         ("return true;", "return true;"),
    //         ("return foobar;", "return foobar;"),
    //     ];

    //     run_test(&test_case);
    // }
}
