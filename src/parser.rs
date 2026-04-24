use crate::token::Token;
use crate::lexer::Lexer;
use crate::ast::*;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum Precedence {
    Lowest,
    Equals,      // ==
    LessGreater, // > or <
    Sum,         // +
    Product,     // *
    Prefix,      // -X or !X
    Call,        // myFunction(X)
}

pub fn token_to_precedence(token: &Token) -> Precedence {
    match token {
        Token::Asterisk | Token::ForwardSlash => Precedence::Product,
        Token::Plus | Token::Dash => Precedence::Sum,
        Token::Equal | Token::NotEqual => Precedence::Equals,
        Token::LessThan | Token::GreaterThan => Precedence::LessGreater,
        Token::LParen => Precedence::Call,
        _ => Precedence::Lowest,
    }
}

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

    pub fn parse_program(&mut self) -> Result<Program, ParserErrors> {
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
            _ => self.parse_expression_statement(),

        }
    }

    fn parse_block_statement(&mut self) -> Result<BlockStatement, ParserError> {
        self.next_token();
        let mut block_stmt = Vec::new();
        while !(self.current_token == Token::RBrace) && !(self.current_token == Token::Eof) {
            match self.parse_statement() {
                Ok(stmt) => block_stmt.push(stmt),
                Err(err) => self.errors.push(err),
            }
            self.next_token();
        }
        Ok(block_stmt)
    }

    fn parse_let_statement(&mut self) -> Result<Statement, ParserError> {
        let ident = match &self.peek_token {
            Token::Ident(id) => id.clone(),
            t => {
                return Err(self.error_no_identifier(t));
            }
        };
        self.next_token();
        self.expect_peek(&Token::Assign)?;
        self.next_token();

        let expr = self.parse_expression(Precedence::Lowest)?;

        // now get expression
        if self.peek_token_is(&Token::Semicolon) {
            self.next_token();
        }
        Ok(Statement::Let(Token::Ident(ident), expr))
    }

    fn parse_return_statement(&mut self) -> Result<Statement, ParserError> {
        self.next_token();

        let expr = self.parse_expression(Precedence::Lowest)?;

        if self.peek_token_is(&Token::Semicolon) {
            self.next_token();
        }
        Ok(Statement::Return(expr))
    }

    fn parse_expression_statement(&mut self) -> Result<Statement, ParserError> {
        let expr = self.parse_expression(Precedence::Lowest)?;

        if self.peek_token_is(&Token::Semicolon) {
            self.next_token();
        }
        Ok(Statement::Expr(expr))
    }

    fn parse_expression(&mut self, precedence: Precedence) -> Result<Expression, ParserError> {
        let mut left_expr = match &self.current_token {
            Token::Ident(id) => Ok(Expression::Ident(id.clone())),
            Token::Integer(i) => Ok(Expression::Lit(Literal::Integer(*i))),
            Token::True => Ok(Expression::Lit(Literal::Boolean(true))),
            Token::False => Ok(Expression::Lit(Literal::Boolean(false))),
            Token::Bang | Token::Dash => self.parse_prefix_expression(),
            Token::LParen => {
                self.next_token();
                let expr = self.parse_expression(Precedence::Lowest)?;
                self.expect_peek(&Token::RParen)?;
                Ok(expr)
            },
            Token::If => self.parse_if_expression(),
            Token::Function => self.parse_fn_expression(),
            _ => {
                return Err(self.error_prefix_parse_fn_not_found(&self.current_token));
            }
        };

        while !self.peek_token_is(&Token::Semicolon) && precedence < self.next_token_precedence() {
            match self.peek_token {
                Token::Plus | Token::Dash | Token::Asterisk | Token::ForwardSlash | Token::Equal | Token::NotEqual | Token::LessThan | Token::GreaterThan => {
                    self.next_token();
                    left_expr = self.parse_infix_expression(left_expr?);
                }
                Token::LParen => {
                    self.next_token();
                    left_expr = self.parse_fn_call_expression(left_expr?);
                }
                _ => return Ok(left_expr?),
            }
        }
        Ok(left_expr?)
    }

    fn parse_if_expression(&mut self) -> Result<Expression, ParserError> {
        self.expect_peek(&Token::LParen)?;
        self.next_token();
        let condition = self.parse_expression(Precedence::Lowest)?;
        self.expect_peek(&Token::RParen)?;
        self.expect_peek(&Token::LBrace)?;
        let true_block = self.parse_block_statement()?;

        let false_block = if self.peek_token_is(&Token::Else) {
            self.next_token();
            self.expect_peek(&Token::LBrace)?;
            Some(self.parse_block_statement()?)
        } else {
            None
        };

        Ok(Expression::If(Box::new(condition), true_block, false_block))
    }

    fn parse_fn_expression(&mut self) -> Result<Expression, ParserError> {
        self.expect_peek(&Token::LParen)?;
        let params = self.parse_fn_parameters()?;
        self.expect_peek(&Token::LBrace)?;

        let body = self.parse_block_statement()?;

        Ok(Expression::Function(params, body))
    }

    fn parse_fn_parameters(&mut self) -> Result<Vec<String>, ParserError> {
        let mut identifiers = Vec::new();
        if self.peek_token_is(&Token::RParen) {
            self.next_token();
            return Ok(identifiers);
        }

        self.next_token();
        match &self.current_token {
            Token::Ident(id) => identifiers.push(id.clone()),
            t => return Err(self.error_no_identifier(t)),
        }
        while self.peek_token_is(&Token::Comma) {
            self.next_token();
            self.next_token();
            match &self.current_token {
                Token::Ident(id) => identifiers.push(id.clone()),
                t => return Err(self.error_no_identifier(t)),
            }
        }
        self.expect_peek(&Token::RParen)?;
        Ok(identifiers)
    }

    fn parse_fn_call_expression(&mut self, expr: Expression) -> Result<Expression, ParserError> {
        let args = self.parse_call_arguments()?;
        Ok(Expression::FunctionCall(Box::new(expr), args))
    }

    fn parse_call_arguments(&mut self) -> Result<Vec<Expression>, ParserError> {
        let mut args = Vec::new();
        if self.peek_token_is(&Token::RParen) {
            self.next_token();
            return Ok(args);
        }

        self.next_token();
        args.push(self.parse_expression(Precedence::Lowest)?);
        while self.peek_token_is(&Token::Comma) {
            self.next_token();
            self.next_token();
            args.push(self.parse_expression(Precedence::Lowest)?);
        }
        self.expect_peek(&Token::RParen)?;
        Ok(args)
    }


    fn parse_prefix_expression(&mut self) -> Result<Expression, ParserError> {
        let operator = self.current_token.clone();
        self.next_token();
        let right = self.parse_expression(Precedence::Prefix)?;
        Ok(Expression::Prefix(operator, Box::new(right)))
    }

    fn parse_infix_expression(&mut self, left_expression: Expression) -> Result<Expression, ParserError> {
        let infix = self.current_token.clone();
        let precedence = token_to_precedence(&infix);
        self.next_token();

        let right_expression = self.parse_expression(precedence)?;

        Ok(Expression::Infix(
            infix,
            Box::new(left_expression),
            Box::new(right_expression),
        ))
    }


    fn cur_token_is(&self, t: &Token) -> bool {
        self.current_token == *t
    }

    fn peek_token_is(&self, t: &Token) -> bool {
        self.peek_token == *t
    }

    fn next_token_precedence(&self) -> Precedence {
        token_to_precedence(&self.peek_token)
    }

    fn expect_peek(&mut self, t: &Token) -> Result<(), ParserError> {
        if self.peek_token_is(t) {
            self.next_token();
            Ok(())
        } else {
            Err(self.error_expected_token(&self.peek_token.clone()))
        }
    }

    fn error_no_identifier(&self, token: &Token) -> ParserError {
        ParserError::new(format!("expected next token to be IDENT, got {:?} instead", token.clone()))
    }

    fn error_expected_token(&self, expected: &Token) -> ParserError {
        ParserError::new(format!("expected next token to be {:?}, got {:?} instead", expected.clone(), self.peek_token.clone()))
    }

    fn error_prefix_parse_fn_not_found(&self, token: &Token) -> ParserError {
        ParserError::new(format!("no prefix parse function for {:?} found", token.clone()))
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


    #[test]
    fn test_let_statement() {
        let test_case = [
            ("let x = 5;", "let x = 5;"),
            ("let y = true;", "let y = true;"),
            ("let foobar = 124214;", "let foobar = 124214;"),
        ];

        run_test(&test_case);
    }

    #[test]
    fn test_return_statement() {
        let test_case = [
            ("return 5;", "return 5;"),
            ("return true;", "return true;"),
            ("return foobar;", "return foobar;"),
        ];

        run_test(&test_case);
    }
    #[test]
    fn test_identifier_expression() {
        let test_case = [("foobar;", "foobar")];

        run_test(&test_case);
    }

    #[test]
    fn test_integer_literal_expression() {
        let test_case = [("5;", "5")];

        run_test(&test_case);
    }

    #[test]
    fn test_boolean_literal_expression() {
        let test_case = [("true;", "true"), ("false;", "false")];
        run_test(&test_case);
    }

    #[test]
    fn test_prefix_expression() {
        let test_case = [
            ("!5;", "(!5)"),
            ("-15", "(-15)"),
            ("!foobar;", "(!foobar)"),
            ("-foobar;", "(-foobar)"),
            ("!true;", "(!true)"),
            ("!false;", "(!false)"),
        ];

        run_test(&test_case);
    }

    #[test]
    fn test_parse_infix_expression() {
        let test_case = [
            ("5 + 5;", "(5 + 5)"),
            ("5 - 5;", "(5 - 5)"),
            ("5 * 5;", "(5 * 5)"),
            ("5 / 5;", "(5 / 5)"),
            ("5 > 5;", "(5 > 5)"),
            ("5 < 5;", "(5 < 5)"),
            ("5 == 5;", "(5 == 5)"),
            ("5 != 5;", "(5 != 5)"),
            ("true == true", "(true == true)"),
            ("true != false", "(true != false)"),
            ("false == false", "(false == false)"),
        ];

        run_test(&test_case);
    }
    #[test]
    fn test_operator_precedence() {
        let test_case = [
            ("-a * b", "((-a) * b)"),
            ("!-a", "(!(-a))"),
            ("a + b + c", "((a + b) + c)"),
            ("a + b - c", "((a + b) - c)"),
            ("a * b * c", "((a * b) * c)"),
            ("a * b / c", "((a * b) / c)"),
            ("a + b / c", "(a + (b / c))"),
            ("a + b * c + d / e - f", "(((a + (b * c)) + (d / e)) - f)"),
            ("3 + 4; -5 * 5", "(3 + 4)((-5) * 5)"),
            ("5 > 4 == 3 < 4", "((5 > 4) == (3 < 4))"),
            ("5 < 4 != 3 > 4", "((5 < 4) != (3 > 4))"),
            (
                "3 + 4 * 5 == 3 * 1 + 4 * 5",
                "((3 + (4 * 5)) == ((3 * 1) + (4 * 5)))",
            ),
            ("true", "true"),
            ("false", "false"),
            ("3 > 5 == false", "((3 > 5) == false)"),
            ("3 < 5 == true", "((3 < 5) == true)"),
            ("1 + (2 + 3) + 4", "((1 + (2 + 3)) + 4)"),
            ("(5 + 5) * 2", "((5 + 5) * 2)"),
            ("2 / (5 + 5)", "(2 / (5 + 5))"),
            ("(5 + 5) * 2 * (5 + 5)", "(((5 + 5) * 2) * (5 + 5))"),
            ("-(5 + 5)", "(-(5 + 5))"),
            ("!(true == true)", "(!(true == true))"),
        ];
        run_test(&test_case);
    }

    #[test]
    fn test_if_expression() {
        let test_case = [("if (x < y) { x }", "if (x < y) { x }")];
        run_test(&test_case);
    }

    #[test]
    fn test_if_else_expression() {
        let test_case = [("if (x < y) { x } else { y }", "if (x < y) { x } else { y }")];
        run_test(&test_case);
    }

    #[test]
    fn test_function_expression() {
        let test_case = [
            ("fn() {};", "fn() {...}"),
            ("fn(x) {};", "fn(x) {...}"),
            ("fn(x, y, z) {};", "fn(x, y, z) {...}"),
        ];
        run_test(&test_case);
    }

    #[test]
    fn test_fn_call_expression() {
        let test_case = [("add(1, 2 * 3, 4 + 5);", "add(1, (2 * 3), (4 + 5))")];
        run_test(&test_case);
    }

}
