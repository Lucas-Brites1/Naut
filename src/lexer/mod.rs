use core::{error, fmt};
use std::{char, string};

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    Identifier(String),
    Mut,

    Colon,
    Semicolon,
    Assign,
    Comma,
    Dot,
    Range,

    Int,
    String,
    Boolean,
    Float,
    Char,
    //Byte,
    Array,
    Vector,

    LeftParen,    // (
    RightParen,   // )
    LeftBrace,    // {
    RightBrace,   // }
    LeftBracket,  // [
    RightBracket, // ]

    Plus,   // +
    Minus,  // -
    Star,   // *
    Slash,  // /
    Power,  // **
    Modulo, // %

    Equal,        // ==
    NotEqual,     // !=
    Not,          // !
    Greater,      // >
    GreaterEqual, // >=
    Less,         // <
    LessEqual,    // <=

    And,
    Or,

    If,
    Else,
    While,
    For,
    In,
    Break,
    Continue,
    Function,
    Return,

    LiteralInteger(i64),
    LiteralString(String),
    LiteralBoolean(bool),
    LiteralFloat(f64),
    LiteralChar(char),
    //LiteralByte(u8),
    Comment,
    Error {
        invalid_char: char,
        position: Position,
    },
    Eof,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    offset: usize,
    pub row: usize,
    pub column: usize,
}

impl Position {
    pub fn new() -> Self {
        Position {
            offset: 0,
            row: 1,
            column: 1,
        }
    }

    pub fn advance_position(&mut self, ch: char) {
        self.offset += ch.len_utf8();
        if ch == '\n' {
            self.row += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
    }
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    position: Position,
}

impl Token {
    pub fn new(token_type: TokenType, position: Position) -> Self {
        Token {
            token_type,
            position,
        }
    }

    pub fn row(&self) -> usize {
        self.position.row
    }

    pub fn column(&self) -> usize {
        self.position.column
    }
}

pub struct Lexer<'a> {
    input: &'a str,
    chars: std::iter::Peekable<std::str::Chars<'a>>,
    position: Position,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Lexer {
            input,
            chars: input.chars().peekable(),
            position: Position::new(),
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens_vec: Vec<Token> = Vec::new();

        loop {
            let token = self.next_token();
            let is_eof = matches!(token.token_type, TokenType::Eof);
            tokens_vec.push(token);
            if is_eof {
                break;
            }
        }

        tokens_vec
    }

    fn next_token(&mut self) -> Token {
        self.skip_whitespaces();
        let start_position = self.position;

        match self.peek_next_char() {
            None => Token::new(TokenType::Eof, start_position),
            Some(ch) => match ch {
                '0'..='9' => self.read_numbers(),
                'a'..='z' | 'A'..='Z' | '_' => self.read_identifiers(),
                '"' => self.read_string_literal(),
                '+' => {
                    self.advance_to_next_char();
                    Token::new(TokenType::Plus, start_position)
                }
                '-' => {
                    self.advance_to_next_char();
                    Token::new(TokenType::Minus, start_position)
                }
                '*' => {
                    self.advance_to_next_char();
                    if self.peek_next_char() == Some('*') {
                        self.advance_to_next_char();
                        return Token::new(TokenType::Power, start_position);
                    }

                    Token::new(TokenType::Star, start_position)
                }
                '%' => {
                    self.advance_to_next_char();
                    Token::new(TokenType::Modulo, start_position)
                }
                '/' => {
                    self.advance_to_next_char();
                    if self.peek_next_char() == Some('/') {
                        self.advance_to_next_char();
                        self.skip_single_line_comment();
                        return self.next_token();
                    } else if self.peek_next_char() == Some('*') {
                        let invalid_char = ch;
                        let error_position = self.position;
                        self.advance_to_next_char();
                        if self.skip_multi_lines_comment() {
                            return self.next_token();
                        } else {
                            return Token::new(
                                TokenType::Error {
                                    invalid_char,
                                    position: error_position,
                                },
                                error_position,
                            );
                        }
                    }
                    Token::new(TokenType::Slash, start_position)
                }
                ':' => {
                    self.advance_to_next_char();
                    Token::new(TokenType::Colon, start_position)
                }
                ';' => {
                    self.advance_to_next_char();
                    Token::new(TokenType::Semicolon, start_position)
                }
                ',' => {
                    self.advance_to_next_char();
                    Token::new(TokenType::Comma, start_position)
                }
                '.' => {
                    self.advance_to_next_char();
                    if self.peek_next_char() == Some('.') {
                        self.advance_to_next_char();
                        return Token::new(TokenType::Range, start_position);
                    }

                    Token::new(TokenType::Dot, start_position)
                }
                '=' => {
                    self.advance_to_next_char();
                    if self.peek_next_char() == Some('=') {
                        self.advance_to_next_char();
                        return Token::new(TokenType::Equal, start_position);
                    }
                    Token::new(TokenType::Assign, start_position)
                }
                '&' => {
                    let invalid_char = ch;
                    let error_pos = self.position;
                    self.advance_to_next_char();
                    if self.peek_next_char() == Some('&') {
                        self.advance_to_next_char();
                        return Token::new(TokenType::And, start_position);
                    } else {
                        Token::new(
                            TokenType::Error {
                                invalid_char,
                                position: error_pos,
                            },
                            error_pos,
                        )
                    }
                }
                '|' => {
                    let invalid_char = ch;
                    let error_pos = self.position;
                    self.advance_to_next_char();
                    if self.peek_next_char() == Some('|') {
                        self.advance_to_next_char();
                        return Token::new(TokenType::Or, start_position);
                    } else {
                        Token::new(
                            TokenType::Error {
                                invalid_char,
                                position: error_pos,
                            },
                            error_pos,
                        )
                    }
                }
                '(' => {
                    self.advance_to_next_char();
                    Token::new(TokenType::LeftParen, start_position)
                }
                ')' => {
                    self.advance_to_next_char();
                    Token::new(TokenType::RightParen, start_position)
                }
                '{' => {
                    self.advance_to_next_char();
                    Token::new(TokenType::LeftBrace, start_position)
                }
                '}' => {
                    self.advance_to_next_char();
                    Token::new(TokenType::RightBrace, start_position)
                }
                '[' => {
                    self.advance_to_next_char();
                    Token::new(TokenType::LeftBracket, start_position)
                }
                ']' => {
                    self.advance_to_next_char();
                    Token::new(TokenType::RightBracket, start_position)
                }
                '>' => {
                    self.advance_to_next_char();
                    if self.peek_next_char() == Some('=') {
                        self.advance_to_next_char();
                        return Token::new(TokenType::GreaterEqual, start_position);
                    }
                    Token::new(TokenType::Greater, start_position)
                }
                '<' => {
                    self.advance_to_next_char();
                    if self.peek_next_char() == Some('=') {
                        self.advance_to_next_char();
                        return Token::new(TokenType::LessEqual, start_position);
                    }
                    Token::new(TokenType::Less, start_position)
                }
                '!' => {
                    self.advance_to_next_char();
                    if self.peek_next_char() == Some('=') {
                        self.advance_to_next_char();
                        return Token::new(TokenType::NotEqual, start_position);
                    }
                    Token::new(TokenType::Not, start_position)
                }

                _ => {
                    let invalid_char = ch;
                    let error_pos = self.position;
                    self.advance_to_next_char();
                    self.go_to_safety_recovery();
                    Token::new(
                        TokenType::Error {
                            invalid_char,
                            position: error_pos,
                        },
                        error_pos,
                    )
                }
            },
        }
    }

    fn peek_next_char(&mut self) -> Option<char> {
        self.chars.peek().map(|&ch| ch)
    }

    fn advance_to_next_char(&mut self) -> Option<char> {
        if let Some(ch) = self.chars.next() {
            self.position.advance_position(ch);
            Some(ch)
        } else {
            None
        }
    }

    fn skip_whitespaces(&mut self) {
        while let Some(ch) = self.peek_next_char() {
            if ch.is_whitespace() {
                self.advance_to_next_char();
            } else {
                break;
            }
        }
    }

    fn read_numbers(&mut self) -> Token {
        let start_position = self.position;
        let mut number_str: String = String::new();
        let mut has_dot = false;

        while let Some(ch) = self.peek_next_char() {
            if ch.is_numeric() {
                number_str.push(ch);
                self.advance_to_next_char();
            } else if ch == '.' && !has_dot {
                if let Some(next_ch) = self.chars.clone().nth(1) {
                    if next_ch == '.' {
                        break;
                    }
                }
                has_dot = true;
                number_str.push(ch);
                self.advance_to_next_char();
            } else {
                break;
            }
        }

        if has_dot {
            let num: f64 = number_str.parse().unwrap_or(0.0);
            Token::new(TokenType::LiteralFloat(num), start_position)
        } else {
            let num = number_str.parse().unwrap_or(0);
            Token::new(TokenType::LiteralInteger(num), start_position)
        }
    }

    fn read_identifiers(&mut self) -> Token {
        let start_position: Position = self.position;
        let mut identifier = String::new();

        while let Some(ch) = self.peek_next_char() {
            if ch.is_alphanumeric() || ch == '_' {
                identifier.push(ch);
                self.advance_to_next_char();
            } else {
                break;
            }
        }

        let token_type = match identifier.as_str() {
            "mut" => TokenType::Mut,
            "while" => TokenType::While,
            "While" => TokenType::While,
            "func" => TokenType::Function,
            "return" => TokenType::Return,
            "break" => TokenType::Break,
            "continue" => TokenType::Continue,
            "for" => TokenType::For,
            "For" => TokenType::For,
            "in" => TokenType::In,
            "if" => TokenType::If,
            "If" => TokenType::If,
            "else" => TokenType::Else,
            "Else" => TokenType::Else,
            "int" => TokenType::Int,
            "integer" => TokenType::Int,
            "str" => TokenType::String,
            "string" => TokenType::String,
            "bool" => TokenType::Boolean,
            "boolean" => TokenType::Boolean,
            "float" => TokenType::Float,
            "char" => TokenType::Char,
            "array" => TokenType::Array,
            "arr" => TokenType::Array,
            "vector" => TokenType::Vector,
            "vec" => TokenType::Vector,
            "true" => TokenType::LiteralBoolean(true),
            "false" => TokenType::LiteralBoolean(false),
            _ => TokenType::Identifier(identifier),
        };

        Token::new(token_type, start_position)
    }

    fn read_string_literal(&mut self) -> Token {
        let start_position: Position = self.position;
        let mut string_content = String::new();
        self.advance_to_next_char();

        while let Some(ch) = self.peek_next_char() {
            if ch == '"' {
                self.advance_to_next_char();
                break;
            } else if ch == '\'' {
                self.advance_to_next_char();
                if let Some(char_content) = self.advance_to_next_char() {
                    if char_content == '\\' {
                        if let Some(escape_char) = self.advance_to_next_char() {
                            let actual_char = match escape_char {
                                'n' => '\n',
                                't' => '\t',
                                'r' => '\r',
                                '\\' => '\\',
                                _ => escape_char,
                            };
                            self.advance_to_next_char();
                            return Token::new(TokenType::LiteralChar(actual_char), start_position);
                        }
                    } else {
                        self.advance_to_next_char();
                        return Token::new(TokenType::LiteralChar(char_content), start_position);
                    }
                }
            } else if ch == '\\' {
                self.advance_to_next_char();
                if let Some(escape_char) = self.peek_next_char() {
                    match escape_char {
                        'n' => string_content.push('\n'),
                        't' => string_content.push('\t'),
                        'r' => string_content.push('\r'),
                        '\\' => string_content.push('\\'),
                        '"' => string_content.push('"'),
                        _ => {
                            string_content.push('\\');
                            string_content.push(escape_char);
                        }
                    }
                }
                self.advance_to_next_char();
            } else {
                string_content.push(ch);
                self.advance_to_next_char();
            }
        }

        Token::new(TokenType::LiteralString(string_content), start_position)
    }

    fn skip_single_line_comment(&mut self) {
        while let Some(ch) = self.peek_next_char() {
            if ch == '\n' {
                break;
            }
            self.advance_to_next_char();
        }
    }

    fn skip_multi_lines_comment(&mut self) -> bool {
        while let Some(ch) = self.advance_to_next_char() {
            if ch == '*' && self.peek_next_char() == Some('/') {
                self.advance_to_next_char();
                return true;
            }
        }
        false
    }

    fn go_to_safety_recovery(&mut self) {
        while let Some(ch) = self.peek_next_char() {
            match ch {
                ';' | '\n' => {
                    break;
                }
                '{' | '}' => {
                    break;
                }
                ' ' | '\t' => {
                    break;
                }
                _ => {
                    self.advance_to_next_char();
                }
            }
        }
    }
}

impl fmt::Display for TokenType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenType::Identifier(name) => write!(f, "{}", name),
            TokenType::Mut => write!(f, "mut"),
            TokenType::If => write!(f, "if"),
            TokenType::While => write!(f, "while"),
            TokenType::For => write!(f, "for"),
            TokenType::Break => write!(f, "break"),
            TokenType::Continue => write!(f, "continue"),
            TokenType::In => write!(f, "in"),
            TokenType::Range => write!(f, "range"),
            TokenType::Function => write!(f, "function"),
            TokenType::Return => write!(f, "return"),
            TokenType::Colon => write!(f, "colon"),
            TokenType::Semicolon => write!(f, "semicolon"),
            TokenType::Comma => write!(f, "comma"),
            TokenType::Dot => write!(f, "dot"),
            TokenType::Assign => write!(f, "assign"),
            TokenType::Int => write!(f, "int"),
            TokenType::Float => write!(f, "float"),
            TokenType::Else => write!(f, "else"),
            TokenType::String => write!(f, "string"),
            TokenType::Boolean => write!(f, "boolean"),
            TokenType::Char => write!(f, "char"),
            TokenType::Array => write!(f, "array"),
            TokenType::Vector => write!(f, "vector"),
            TokenType::Plus => write!(f, "+"),
            TokenType::Minus => write!(f, "-"),
            TokenType::Star => write!(f, "*"),
            TokenType::Slash => write!(f, "/"),
            TokenType::Power => write!(f, "**"),
            TokenType::Modulo => write!(f, "%"),
            TokenType::LeftParen => write!(f, "("),
            TokenType::RightParen => write!(f, ")"),
            TokenType::LeftBracket => write!(f, "["),
            TokenType::RightBracket => write!(f, "]"),
            TokenType::LeftBrace => write!(f, "{{"),
            TokenType::RightBrace => write!(f, "}}"),
            TokenType::Comment => write!(f, "//"),
            TokenType::Equal => write!(f, "=="),
            TokenType::NotEqual => write!(f, "!="),
            TokenType::Greater => write!(f, ">"),
            TokenType::GreaterEqual => write!(f, ">="),
            TokenType::Less => write!(f, "<"),
            TokenType::LessEqual => write!(f, "<="),
            TokenType::LiteralInteger(n) => write!(f, "integer '{}'", n),
            TokenType::LiteralString(s) => write!(f, "string '\"{}\"'", s),
            TokenType::LiteralBoolean(b) => write!(f, "boolean '{}'", b),
            TokenType::LiteralFloat(fl) => write!(f, "float '{}'", fl),
            TokenType::LiteralChar(c) => write!(f, "char '{}'", c),
            TokenType::Not => write!(f, "!"),
            TokenType::And => write!(f, "&&"),
            TokenType::Or => write!(f, "||"),
            TokenType::Error {
                invalid_char,
                position,
            } => write!(
                f,
                "Error at {}:{}, char: {}",
                position.row, position.column, invalid_char
            ),
            TokenType::Eof => write!(f, "eof"),
        }
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if matches!(self.token_type, TokenType::Semicolon) {
            writeln!(
                f,
                "{} at {}:{}",
                self.token_type, self.position.row, self.position.column
            )
        } else {
            write!(
                f,
                "{} at {}:{}",
                self.token_type, self.position.row, self.position.column
            )
        }
    }
}
