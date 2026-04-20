// 
use crate::token::Token;

pub struct Lexer {
    input: Vec<u8>,
    position: usize,
    read_position: usize,
    current_char: u8,
}

// make a simple lexer constuctor that is also a stub
impl Lexer {
    pub fn new(input: String) -> Lexer {
        let mut l = Lexer {
            input: input.into_bytes(),
            position: 0,
            read_position: 0,
            current_char: 0,
        };
        l.read_char();
        l
    }

    fn read_char(&mut self) {
        if self.read_position >= self.input.len() {
            self.current_char = 0;
        } else {
            self.current_char = self.input[self.read_position];
        }
        self.position = self.read_position;
        self.read_position += 1;

    }

    fn peak_char(&mut self) -> u8 {
        if self.read_position >= self.input.len() {
            return 0;
        } else {
            return self.input[self.read_position];
        }
    }

    fn read_number(&mut self) -> i32 {
        let position = self.position;
        while self.current_char.is_ascii_digit() {
            self.read_char();
        }
        String::from_utf8(self.input[position..self.position].to_vec())
            .unwrap()
            .parse::<i32>()
            .unwrap()
    }

    fn read_identifer(&mut self) -> String {
        let position = self.position;
        while Self::is_letter(self.current_char) {
            self.read_char();
        }
        // get slice
        String::from_utf8(self.input[position..self.position].to_vec()).unwrap()
    }

    fn skip_whitespace(&mut self) {
        while self.current_char.is_ascii_whitespace() {
            self.read_char();
        }
    }

    fn is_letter(ch: u8) -> bool {
        ch.is_ascii_alphabetic() || ch == b'_'
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();
        let token = match self.current_char {
            0 => Token::Eof,
            b'{' => Token::LBrace,
            b'}' => Token::RBrace,
            b'(' => Token::LParen,
            b')' => Token::RParen,
            b',' => Token::Comma,
            b';' => Token::Semicolon,
            b'+' => Token::Plus,
            b'-' => Token::Dash,
            b'>' => Token::GreaterThan,
            b'<' => Token::LessThan,
            b'/' => Token::ForwardSlash,
            b'*' => Token::Asterisk,
            // handle special cases with ! and =
            b'!' => {
                if self.peak_char() == b'=' {
                    self.read_char();
                    Token::NotEqual
                } else {
                    Token::Bang
                }
            },
            b'=' => {
                if self.peak_char() == b'=' {
                    self.read_char();
                    Token::Equal
                } else {
                    Token::Assign
                }
            },
            // alphabetical characters here;
            c => {
                if Self::is_letter(c) {
                    let ident = self.read_identifer();
                    // match the identifier
                    return match ident.as_str() {
                        "fn" => Token::Function,
                        "let" => Token::Let,
                        "true" => Token::True,
                        "false" => Token::False,
                        "if" => Token::If,
                        "else" => Token::Else,
                        "return" => Token::Return,
                        _ => Token::Ident(ident),
                    }
                } else if c.is_ascii_digit() {
                    let number = self.read_number();
                    return Token::Integer(number);
                } else {
                    Token::Illegal
                }
            }
        };

        self.read_char();

        return token;
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_next_token() -> Result<(), Box<dyn std::error::Error>> {
        let input = "=+(){},;";
        let mut lexer = Lexer::new(input.to_string());

        let expected_tokens = vec![
            Token::Assign,
            Token::Plus,
            Token::LParen,
            Token::RParen,
            Token::LBrace,
            Token::RBrace,
            Token::Comma,
            Token::Semicolon,
            Token::Eof,
        ];

        for expected in expected_tokens {
            let token = lexer.next_token();
            assert_eq!(token, expected);
        }
        Ok(())
    }

    #[test]
    fn test_tokenize_program() -> Result<(), Box<dyn std::error::Error>> {
        let test_program = "let five = 5;\
                     let ten = 10;\
                     let add = fn(x, y) { x + y;}; \
                     let result = add(five, ten); \
                     !-/*5; \
                     5 < 10 > 5; \
                     if (5 < 10) { \
                        return true; \
                     } else { \
                        return false; \
                     } \
                     10 == 10; \
                     10 != 9;";
        let mut lexer = Lexer::new(test_program.into());

        let expected = vec![
            Token::Let,
            Token::Ident("five".to_string()),
            Token::Assign,
            Token::Integer(5),
            Token::Semicolon,
            Token::Let,
            Token::Ident("ten".to_string()),
            Token::Assign,
            Token::Integer(10),
            Token::Semicolon,
            Token::Let,
            Token::Ident("add".to_string()),
            Token::Assign,
            Token::Function,
            Token::LParen,
            Token::Ident("x".to_string()),
            Token::Comma,
            Token::Ident("y".to_string()),
            Token::RParen,
            Token::LBrace,
            Token::Ident("x".to_string()),
            Token::Plus,
            Token::Ident("y".to_string()),
            Token::Semicolon,
            Token::RBrace,
            Token::Semicolon,
            Token::Let,
            Token::Ident("result".to_string()),
            Token::Assign,
            Token::Ident("add".to_string()),
            Token::LParen,
            Token::Ident("five".to_string()),
            Token::Comma,
            Token::Ident("ten".to_string()),
            Token::RParen,
            Token::Semicolon,

            Token::Bang,
            Token::Dash,
            Token::ForwardSlash,
            Token::Asterisk,
            Token::Integer(5),
            Token::Semicolon,
            Token::Integer(5),
            Token::LessThan,
            Token::Integer(10),
            Token::GreaterThan,
            Token::Integer(5),
            Token::Semicolon,
            Token::If,
            Token::LParen,
            Token::Integer(5),
            Token::LessThan,
            Token::Integer(10),
            Token::RParen,
            Token::LBrace,
            Token::Return,
            Token::True,
            Token::Semicolon,
            Token::RBrace,
            Token::Else,
            Token::LBrace,
            Token::Return,
            Token::False,
            Token::Semicolon,
            Token::RBrace,
            Token::Integer(10),
            Token::Equal,
            Token::Integer(10),
            Token::Semicolon,
            Token::Integer(10),
            Token::NotEqual,
            Token::Integer(9),
            Token::Semicolon,
            Token::Eof,
        ];

        for expected_token in expected {
            let token = lexer.next_token();
            assert_eq!(token, expected_token);
        }
        Ok(())
    }
}
