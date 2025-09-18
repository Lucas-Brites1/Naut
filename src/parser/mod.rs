use core::fmt;

use crate::lexer::{Position, Token, TokenType};

#[derive(Debug, Clone)]
pub enum BinaryOperation {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Power,

    Equal,
    NotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,

    And,
    Or,
    /*
    // Bitwise (se precisar)
    BitwiseAnd,
    BitwiseOr,
    BitwiseXor,
    LeftShift,
    RightShift,
    */
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    None,
    String,
    Boolean,
    Integer,
    Float,
    Char,
    Array(Box<Type>),
    Vec(Box<Type>),
    Tuple(Vec<Type>),
}

#[derive(Debug, Clone)]
pub enum UnaryOperation {
    Plus,
    Minus,
    Not,
}

#[derive(Debug, Clone)]
pub struct Parameter {
    pub name: String,
    pub param_type: Type,
}

impl Parameter {
    pub fn new(name: String, param_type: Type) -> Self {
        Parameter { name, param_type }
    }
}

#[derive(Debug, Clone)]
pub enum Expression {
    Operation {
        left: Box<Expression>,
        operator: BinaryOperation,
        right: Box<Expression>,
    },
    UnaryOperation {
        operator: UnaryOperation,
        operand: Box<Expression>,
    },
    FunctionCall {
        name: String,
        arguments: Vec<Expression>,
    },
    String(String),
    Variable(String),
    Integer(i64),
    Boolean(bool),
    Float(f64),
    Char(char),
    Range {
        start: i64,
        end: i64,
        inclusive: bool,
    },
    Array(Vec<Expression>),
    Vector(Vec<Expression>),
    Tuple(Vec<Expression>),
    IndexAcess {
        object: Box<Expression>,
        index: Box<Expression>,
    },
}

#[derive(Debug, Clone)]
pub enum Statement {
    Declaration {
        var_is_mutable: bool,
        var_name: String,
        var_type: Option<Type>,
        var_value: Expression,
    },
    Assignment {
        var_target: String,
        var_value: Expression,
    },
    If {
        condition: Expression,
        then_block: Vec<Statement>,
        else_block: Option<Vec<Statement>>,
    },
    While {
        condition: Expression,
        while_block: Vec<Statement>,
    },
    For {
        for_scope: bool,
        variable: String,
        var_type: Type,
        iterable: Expression,
        for_block: Vec<Statement>,
    },
    Break,
    Continue,
    Function {
        name: String,
        parameters: Vec<Parameter>,
        return_type: Option<Type>,
        body: Vec<Statement>,
    },
    Return {
        value: Option<Expression>,
    },
    ExpressionStatement(Expression),
}

#[derive(Debug, Clone)]
pub enum ParserError {
    UnexpectedToken {
        expected: String,
        found: Token,
        source_line: String,
    },
    UnexpectedEndOfFile {
        expected: String,
        last_token: Token,
    },
    InvalidSyntax {
        message: String,
        found: Token,
    },
    LexicalError {
        ch: char,
        position: Position,
        source_line: String,
    },
}

pub type ParserResult<T> = Result<T, ParserError>;

pub struct Parser<'a> {
    tokens: &'a [Token],
    position: usize,
    errors: Vec<ParserError>,
    source_lines: Vec<&'a str>,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token], source: &'a str) -> Self {
        assert!(!tokens.is_empty(), "Token list cannot be empty");
        Parser {
            tokens,
            position: 0,
            source_lines: source.lines().collect(),
            errors: Vec::new(),
        }
    }

    fn current_token(&mut self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn current_token_matches(&mut self, token_type: &TokenType) -> bool {
        if let Some(token) = self.current_token() {
            std::mem::discriminant(&token.token_type) == std::mem::discriminant(&token_type)
        } else {
            false
        }
    }

    fn is_at_end(&mut self) -> bool {
        match self.current_token() {
            Some(token) => matches!(token.token_type, TokenType::Eof),
            None => true,
        }
    }

    fn advance(&mut self) {
        self.position += 1
    }

    fn peek(&self, offset: usize) -> Option<&Token> {
        self.tokens.get(self.position + offset)
    }

    fn consume(&mut self, expected: TokenType) -> bool {
        if let Some(token) = self.current_token() {
            if token.token_type == expected {
                self.advance();
                true
            } else {
                false
            }
        } else {
            false
        }
    }

    pub fn has_errors(&self) -> bool {
        self.errors.len() >= 1
    }

    pub fn get_errors(&self) -> Vec<ParserError> {
        self.errors.clone()
    }
}

impl<'a> Parser<'a> {
    fn expect_token(&mut self, expected: &TokenType) -> ParserResult<()> {
        if let Some(token) = self.current_token().cloned() {
            if std::mem::discriminant(&token.token_type) == std::mem::discriminant(&expected) {
                self.advance();
                Ok(())
            } else {
                Err(ParserError::UnexpectedToken {
                    expected: expected.to_string(),
                    found: token.clone(),
                    source_line: self
                        .source_lines
                        .get(token.row() - 1)
                        .unwrap_or(&"")
                        .to_string(),
                })
            }
        } else {
            Err(ParserError::UnexpectedEndOfFile {
                expected: expected.to_string(),
                last_token: self.tokens.last().unwrap().clone(),
            })
        }
    }

    fn parse_identifier(&mut self) -> ParserResult<String> {
        if let Some(token) = self.current_token() {
            let token = token.clone();
            match token.token_type {
                TokenType::Identifier(name) => {
                    self.advance();
                    Ok(name)
                }
                _ => Err(ParserError::UnexpectedToken {
                    expected: "identifier".to_string(),
                    found: token.clone(),
                    source_line: self
                        .source_lines
                        .get(token.row() - 1)
                        .unwrap_or(&"")
                        .to_string(),
                }),
            }
        } else {
            Err(ParserError::UnexpectedEndOfFile {
                expected: "identifier".to_string(),
                last_token: self.tokens.last().unwrap().clone(),
            })
        }
    }

    fn parse_type(&mut self) -> ParserResult<Type> {
        if let Some(token) = self.current_token() {
            let token_clone = token.clone();
            let typ: Type = match &token.token_type {
                TokenType::Int => Type::Integer,
                TokenType::Float => Type::Float,
                TokenType::String => Type::String,
                TokenType::Boolean => Type::Boolean,
                TokenType::Char => Type::Char,
                TokenType::Array => {
                    // Array[int]
                    self.advance();
                    self.expect_token(&TokenType::LeftBracket)?;
                    let inner_type = self.parse_type()?;
                    self.expect_token(&TokenType::RightBracket)?;
                    return Ok(Type::Array(Box::new(inner_type)));
                }
                TokenType::Vector => {
                    self.advance();
                    if self.current_token_matches(&TokenType::LeftBracket) {
                        // Vec[int] = [] -> homogeneo
                        self.advance();
                        if self.current_token_matches(&TokenType::RightBracket) {
                            self.advance();
                            return Ok(Type::Vec(Box::new(Type::None)));
                        }

                        let inner_type = self.parse_type()?;
                        self.expect_token(&TokenType::RightBracket)?;
                        return Ok(Type::Vec(Box::new(inner_type)));
                    } else {
                        // Vec = []; -> heterogeno
                        return Ok(Type::Vec(Box::new(Type::None)));
                    }
                }
                TokenType::LeftBracket => {
                    self.advance();
                    let inner_type = self.parse_type()?;
                    self.expect_token(&TokenType::RightBracket)?;
                    return Ok(Type::Array(Box::new(inner_type)));
                }
                TokenType::LeftParen => {
                    self.advance();
                    let mut types = Vec::new();

                    if !self.current_token_matches(&TokenType::RightParen) {
                        types.push(self.parse_type()?);

                        while self.current_token_matches(&TokenType::Comma) {
                            self.advance();
                            types.push(self.parse_type()?);
                        }
                    }

                    self.expect_token(&TokenType::RightParen)?;
                    return Ok(Type::Tuple(types));
                }
                _ => {
                    return Err(ParserError::UnexpectedToken {
                        expected: "type".to_string(),
                        found: token.clone(),
                        source_line: self
                            .source_lines
                            .get(token_clone.row() - 1)
                            .unwrap_or(&"")
                            .to_string(),
                    });
                }
            };
            self.advance();
            Ok(typ)
        } else {
            Err(ParserError::UnexpectedEndOfFile {
                expected: "type".to_string(),
                last_token: self.tokens.last().unwrap().clone(),
            })
        }
    }

    fn parse_variable_declaration(&mut self, is_mutable: bool) -> ParserResult<Statement> {
        // <mut> name: type = value;
        let var_name = self.parse_identifier()?;
        self.expect_token(&TokenType::Colon)?;
        let var_type: Type = self.parse_type()?;
        self.expect_token(&TokenType::Assign)?;
        let var_value: Expression = self.parse_logical_operators()?;
        self.expect_token(&TokenType::Semicolon)?;

        Ok(Statement::Declaration {
            var_is_mutable: is_mutable,
            var_name,
            var_type: Some(var_type),
            var_value,
        })
    }

    fn parse_variable_assignment(&mut self) -> ParserResult<Statement> {
        let var_target_name: String = self.parse_identifier()?;
        self.expect_token(&TokenType::Assign)?;
        let var_target_value: Expression = self.parse_logical_operators()?;
        self.expect_token(&TokenType::Semicolon)?;

        Ok(Statement::Assignment {
            var_target: var_target_name,
            var_value: var_target_value,
        })
    }

    fn parse_block(&mut self) -> ParserResult<Vec<Statement>> {
        self.expect_token(&TokenType::LeftBrace)?;
        let mut statements: Vec<Statement> = Vec::new();

        while !self.current_token_matches(&TokenType::RightBrace) && !self.is_at_end() {
            if let Ok(stmt) = self.parse_statements() {
                statements.push(stmt);
            } else {
                break;
            }
        }

        self.expect_token(&TokenType::RightBrace)?;
        Ok(statements)
    }

    fn parse_if_statement(&mut self) -> ParserResult<Statement> {
        self.expect_token(&TokenType::If)?;
        let conditional: Expression = self.parse_logical_operators()?;
        let then_block: Vec<Statement> = self.parse_block()?;

        let else_block = if self.current_token_matches(&TokenType::Else) {
            self.advance();
            Some(self.parse_block()?)
        } else {
            None
        };

        Ok(Statement::If {
            condition: conditional,
            then_block,
            else_block,
        })
    }

    fn parse_while_statement(&mut self) -> ParserResult<Statement> {
        self.expect_token(&TokenType::While)?;
        let conditional: Expression = self.parse_logical_operators()?;
        let while_block: Vec<Statement> = self.parse_block()?;

        Ok(Statement::While {
            condition: conditional,
            while_block,
        })
    }

    fn parse_range(&mut self) -> ParserResult<Expression> {
        let start_value = if let Some(token) = self.current_token() {
            match &token.token_type {
                TokenType::LiteralInteger(n) => {
                    let val = *n;
                    self.advance();
                    val
                }
                _ => {
                    return Err(ParserError::InvalidSyntax {
                        message: "Range start must be an integer literal".to_string(),
                        found: token.clone(),
                    });
                }
            }
        } else {
            return Err(ParserError::UnexpectedEndOfFile {
                expected: "integer".to_string(),
                last_token: self.tokens.last().unwrap().clone(),
            });
        };

        self.expect_token(&TokenType::Range)?;

        let is_inclusive = if self.current_token_matches(&TokenType::Assign) {
            self.advance();
            true
        } else {
            false
        };

        let end_value = if let Some(token) = self.current_token() {
            match &token.token_type {
                TokenType::LiteralInteger(n) => {
                    let val = *n;
                    self.advance();
                    val
                }
                _ => {
                    return Err(ParserError::InvalidSyntax {
                        message: "Range end must be an integer literal".to_string(),
                        found: token.clone(),
                    });
                }
            }
        } else {
            return Err(ParserError::UnexpectedEndOfFile {
                expected: "integer".to_string(),
                last_token: self.tokens.last().unwrap().clone(),
            });
        };

        Ok(Expression::Range {
            start: start_value,
            end: end_value,
            inclusive: is_inclusive,
        })
    }

    fn parse_expression_list(&mut self, end_token: &TokenType) -> ParserResult<Vec<Expression>> {
        let mut expressions: Vec<Expression> = Vec::new();
        while !self.is_at_end() && !self.current_token_matches(&end_token) {
            expressions.push(self.parse_logical_operators()?);
            if self.current_token_matches(&TokenType::Comma) {
                self.advance();
            } else {
                break;
            }
        }

        self.expect_token(end_token)?;
        Ok(expressions)
    }

    fn parse_for_statement(&mut self) -> ParserResult<Statement> {
        // for i in 0..10 {}
        // for i:int in 0..10 {}
        self.expect_token(&TokenType::For)?;

        let mut internal_scope = false;
        let (var_name, var_type) =
            if self.current_token_matches(&TokenType::Identifier("".to_string())) {
                let name = self.parse_identifier()?;
                let var_type = if let Some(token) = self.current_token() {
                    if token.token_type == TokenType::Colon {
                        self.advance();
                        internal_scope = true;
                        self.parse_type()?
                    } else {
                        Type::None
                    }
                } else {
                    Type::None
                };
                (name, var_type)
            } else {
                let token = self.current_token().unwrap().clone();
                return Err(ParserError::UnexpectedToken {
                    expected: "identifier".to_string(),
                    found: token.clone(),
                    source_line: self
                        .source_lines
                        .get(token.row() - 1)
                        .unwrap_or(&"")
                        .to_string(),
                });
            };

        self.expect_token(&TokenType::In)?;
        let range: Expression = self.parse_range()?;
        let for_block: Vec<Statement> = self.parse_block()?;

        Ok(Statement::For {
            for_scope: internal_scope,
            variable: var_name,
            var_type,
            iterable: range,
            for_block,
        })
    }

    fn parse_function_arguments(&mut self) -> ParserResult<Vec<Expression>> {
        // nome_func(23+3, "lucas", true);
        self.expect_token(&TokenType::LeftParen)?;
        Ok(self.parse_expression_list(&TokenType::RightParen)?)
    }

    fn parse_function_parameters(&mut self) -> ParserResult<Vec<Parameter>> {
        let mut params: Vec<Parameter> = Vec::new();
        self.expect_token(&TokenType::LeftParen)?;

        while !self.current_token_matches(&TokenType::RightParen) && !self.is_at_end() {
            let param_name: String = self.parse_identifier()?;
            self.expect_token(&TokenType::Colon)?;
            let param_type: Type = self.parse_type()?;
            params.push(Parameter::new(param_name, param_type));
            if !self.current_token_matches(&TokenType::Comma) {
                break;
            } else {
                self.advance();
            }
        }

        self.advance();
        Ok(params)
    }

    fn parse_function_statement(&mut self) -> ParserResult<Statement> {
        // func func_name(param1: type, param2: type) type {}
        self.expect_token(&TokenType::Function)?;
        let func_name: String = self.parse_identifier()?;
        let params: Vec<Parameter> = self.parse_function_parameters()?;
        let return_type: Type = self.parse_type().unwrap_or(Type::None);
        let body: Vec<Statement> = self.parse_block()?;

        Ok(Statement::Function {
            name: func_name,
            parameters: params,
            return_type: Some(return_type),
            body,
        })
    }

    fn parse_return_statement(&mut self) -> ParserResult<Statement> {
        self.expect_token(&TokenType::Return)?;

        if self.current_token_matches(&TokenType::Semicolon) {
            Ok(Statement::Return { value: None })
        } else {
            let value: Expression = self.parse_logical_operators()?;
            Ok(Statement::Return { value: Some(value) })
        }
    }
}

impl<'a> Parser<'a> {
    fn get_operation(&mut self, token: &Token) -> ParserResult<BinaryOperation> {
        match &token.token_type {
            TokenType::Plus => Ok(BinaryOperation::Add),
            TokenType::Minus => Ok(BinaryOperation::Subtract),
            TokenType::Star => Ok(BinaryOperation::Multiply),
            TokenType::Slash => Ok(BinaryOperation::Divide),
            TokenType::Equal => Ok(BinaryOperation::Equal),
            TokenType::NotEqual => Ok(BinaryOperation::NotEqual),
            TokenType::Less => Ok(BinaryOperation::LessThan),
            TokenType::LessEqual => Ok(BinaryOperation::LessThanOrEqual),
            TokenType::Greater => Ok(BinaryOperation::GreaterThan),
            TokenType::GreaterEqual => Ok(BinaryOperation::GreaterThanOrEqual),
            TokenType::And => Ok(BinaryOperation::And),
            TokenType::Or => Ok(BinaryOperation::Or),
            TokenType::Power => Ok(BinaryOperation::Power),
            TokenType::Modulo => Ok(BinaryOperation::Modulo),
            _ => Err(ParserError::InvalidSyntax {
                message: "expected math operation symbol".to_string(),
                found: token.clone(),
            }),
        }
    }

    fn parse_primary(&mut self) -> ParserResult<Expression> {
        if let Some(token) = self.current_token().cloned() {
            let expr = match &token.token_type {
                TokenType::LiteralString(s) => Expression::String(s.clone()),
                TokenType::LiteralInteger(i) => Expression::Integer(*i),
                TokenType::LiteralBoolean(b) => Expression::Boolean(*b),
                TokenType::LiteralFloat(fl) => Expression::Float(*fl),
                TokenType::LiteralChar(c) => Expression::Char(*c),
                TokenType::Identifier(name) => {
                    self.advance();
                    if self.current_token_matches(&TokenType::LeftParen) {
                        let arguments = self.parse_function_arguments()?;
                        return Ok(Expression::FunctionCall {
                            name: name.to_string(),
                            arguments,
                        });
                    } else if self.current_token_matches(&TokenType::LeftBracket) {
                        self.advance();
                        let index = self.parse_logical_operators()?;
                        self.expect_token(&TokenType::RightBracket)?;

                        return Ok(Expression::IndexAcess {
                            object: Box::new(Expression::Variable(name.clone())),
                            index: Box::new(index),
                        });
                    }

                    return Ok(Expression::Variable(name.clone()));
                }
                TokenType::LeftParen => {
                    self.advance();
                    let elements = self.parse_expression_list(&TokenType::RightParen)?;

                    if elements.len() == 1 {
                        return Ok(elements.into_iter().next().unwrap());
                    } else {
                        return Ok(Expression::Tuple(elements));
                    }
                }
                TokenType::LeftBracket => {
                    self.advance();
                    let elements = self.parse_expression_list(&TokenType::RightBracket)?;
                    return Ok(Expression::Array(elements));
                }
                _ => {
                    return Err(ParserError::UnexpectedToken {
                        expected: "literal".to_string(),
                        found: token.clone(),
                        source_line: self
                            .source_lines
                            .get(token.row() - 1)
                            .unwrap_or(&"")
                            .to_string(),
                    });
                }
            };
            self.advance();
            Ok(expr)
        } else {
            Err(ParserError::UnexpectedEndOfFile {
                expected: "literal".to_string(),
                last_token: self.tokens.last().unwrap().clone(),
            })
        }
    }

    fn parse_additive(&mut self) -> ParserResult<Expression> {
        let mut left: Expression = self.parse_multiplicative()?;

        while let Some(token) = self.current_token().cloned() {
            match &token.token_type {
                TokenType::Minus | TokenType::Plus => {
                    let op: BinaryOperation = self.get_operation(&token)?;
                    self.advance();
                    let right: Expression = self.parse_multiplicative()?;
                    left = Expression::Operation {
                        left: Box::new(left),
                        operator: op,
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_power(&mut self) -> ParserResult<Expression> {
        let mut left = self.parse_unary_operators()?;

        while let Some(token) = self.current_token().cloned() {
            match &token.token_type {
                TokenType::Power => {
                    let op = self.get_operation(&token)?;
                    self.advance();
                    let right = self.parse_power()?;
                    left = Expression::Operation {
                        left: Box::new(left),
                        operator: op,
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> ParserResult<Expression> {
        let mut left = self.parse_power()?;

        while let Some(token) = self.current_token().cloned() {
            match &token.token_type {
                TokenType::Star | TokenType::Slash | TokenType::Modulo => {
                    let op = self.get_operation(&token)?;
                    self.advance();
                    let right: Expression = self.parse_power()?;
                    left = Expression::Operation {
                        left: Box::new(left),
                        operator: op,
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_comparison(&mut self) -> ParserResult<Expression> {
        let mut left: Expression = self.parse_additive()?;

        while let Some(token) = self.current_token().cloned() {
            match token.token_type {
                TokenType::Equal
                | TokenType::NotEqual
                | TokenType::Less
                | TokenType::Greater
                | TokenType::LessEqual
                | TokenType::GreaterEqual => {
                    let op: BinaryOperation = self.get_operation(&token)?;
                    self.advance();
                    let right: Expression = self.parse_additive()?;
                    left = Expression::Operation {
                        left: Box::new(left),
                        operator: op,
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_unary_operators(&mut self) -> ParserResult<Expression> {
        if let Some(token) = self.current_token().cloned() {
            match token.token_type {
                TokenType::Minus => {
                    self.advance();
                    let expr = self.parse_unary_operators()?;
                    Ok(Expression::UnaryOperation {
                        operator: UnaryOperation::Minus,
                        operand: Box::new(expr),
                    })
                }
                TokenType::Plus => {
                    self.advance();
                    let expr = self.parse_unary_operators()?;
                    Ok(Expression::UnaryOperation {
                        operator: UnaryOperation::Plus,
                        operand: Box::new(expr),
                    })
                }
                TokenType::Not => {
                    self.advance();
                    let expr = self.parse_unary_operators()?;
                    Ok(Expression::UnaryOperation {
                        operator: UnaryOperation::Not,
                        operand: Box::new(expr),
                    })
                }
                _ => self.parse_primary(),
            }
        } else {
            self.parse_primary()
        }
    }

    fn parse_logical_operators(&mut self) -> ParserResult<Expression> {
        let mut left: Expression = self.parse_comparison()?;

        while let Some(token) = self.current_token().cloned() {
            match &token.token_type {
                TokenType::And | TokenType::Or => {
                    let op: BinaryOperation = self.get_operation(&token)?;
                    self.advance();
                    let right: Expression = self.parse_comparison()?;
                    left = Expression::Operation {
                        left: Box::new(left),
                        operator: op,
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }
}

impl<'a> Parser<'a> {
    pub fn parse(&mut self) -> ParserResult<Vec<Statement>> {
        let mut statements: Vec<Statement> = Vec::new();

        while !self.is_at_end() {
            if self.current_token_matches(&TokenType::Semicolon) {
                self.advance();
                continue;
            } else {
                match self.parse_statements() {
                    Ok(stmt) => statements.push(stmt),
                    Err(err) => {
                        self.errors.push(err);
                        self.synchronize();
                    }
                }
            }
        }

        Ok(statements)
    }

    fn skip_semicolons(&mut self) -> ParserResult<Statement> {
        self.advance();
        self.parse_statements()
    }

    fn synchronize(&mut self) {
        while !self.is_at_end() {
            if matches!(
                self.current_token().unwrap().token_type,
                TokenType::Semicolon | TokenType::LeftBrace | TokenType::RightBrace
            ) {
                self.advance();
                break;
            }
            self.advance();
        }
    }

    fn parse_statements(&mut self) -> ParserResult<Statement> {
        if let Some(token) = self.current_token().cloned() {
            match &token.token_type {
                TokenType::Error {
                    invalid_char,
                    position,
                } => {
                    let source_line = self
                        .source_lines
                        .get(position.row - 1)
                        .unwrap_or(&"")
                        .to_string();

                    self.errors.push(ParserError::LexicalError {
                        ch: *invalid_char,
                        position: *position,
                        source_line: source_line,
                    });
                    self.advance();
                    self.parse_statements()
                }
                TokenType::Mut => {
                    self.advance();
                    self.parse_variable_declaration(true)
                }
                TokenType::Identifier(_) => {
                    if let Some(next_token) = self.peek(1) {
                        match next_token.token_type {
                            TokenType::Colon => self.parse_variable_declaration(false),
                            TokenType::Assign => self.parse_variable_assignment(),
                            TokenType::LeftParen => {
                                let expr = self.parse_logical_operators()?;
                                self.expect_token(&TokenType::Semicolon)?;
                                Ok(Statement::ExpressionStatement(expr))
                            }
                            _ => Err(ParserError::UnexpectedToken {
                                expected: "':' or '='".to_string(),
                                found: next_token.clone(),
                                source_line: self
                                    .source_lines
                                    .get(next_token.row() - 1)
                                    .unwrap_or(&"")
                                    .to_string(),
                            }),
                        }
                    } else {
                        Err(ParserError::UnexpectedEndOfFile {
                            expected: "':' or '='".to_string(),
                            last_token: token,
                        })
                    }
                }
                TokenType::If => self.parse_if_statement(),
                TokenType::While => self.parse_while_statement(),
                TokenType::For => self.parse_for_statement(),
                TokenType::Break => {
                    self.advance();
                    self.expect_token(&TokenType::Semicolon)?;
                    Ok(Statement::Break)
                }
                TokenType::Continue => {
                    self.advance();
                    self.expect_token(&TokenType::Semicolon)?;
                    Ok(Statement::Continue)
                }
                TokenType::Function => self.parse_function_statement(),
                TokenType::Return => self.parse_return_statement(),
                TokenType::Semicolon => self.skip_semicolons(),
                TokenType::RightBrace => Err(ParserError::UnexpectedToken {
                    expected: "end of block".to_string(),
                    found: token.clone(),
                    source_line: self
                        .source_lines
                        .get(token.row() - 1)
                        .unwrap_or(&"")
                        .to_string(),
                }),
                _ => Err(ParserError::UnexpectedToken {
                    expected: "statement".to_string(),
                    found: token.clone(),
                    source_line: self
                        .source_lines
                        .get(token.row() - 1)
                        .unwrap_or(&"")
                        .to_string(),
                }),
            }
        } else {
            Err(ParserError::UnexpectedEndOfFile {
                expected: "statement".to_string(),
                last_token: self.tokens.last().unwrap().clone(),
            })
        }
    }
}

impl fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParserError::LexicalError {
                ch,
                position,
                source_line,
            } => {
                writeln!(
                    f,
                    "Error at line {}:{}: Invalid character '{}'",
                    position.row, position.column, ch
                )?;
                writeln!(f, " {} | {}", position.row, source_line)?;
                write!(
                    f,
                    " {} | {}^",
                    " ".repeat(position.row.to_string().len()),
                    " ".repeat(position.column - 1)
                )
            }
            ParserError::InvalidSyntax { message, found } => {
                write!(
                    f,
                    "Syntax error at {}:{}: {}",
                    found.row(),
                    found.column(),
                    message
                )
            }
            ParserError::UnexpectedToken {
                expected,
                found,
                source_line,
            } => {
                write!(
                    f,
                    "Expected '{}' at {}:{}, but found '{}'\n",
                    expected,
                    found.row(),
                    found.column(),
                    found.token_type
                )?;
                writeln!(
                    f,
                    "{}--> line {}:{}",
                    " ".repeat(5),
                    found.row(),
                    found.column()
                )?;
                writeln!(f, "{}|", " ".repeat(5))?;
                writeln!(f, "{:4} | {}", found.row(), source_line)?;
                writeln!(
                    f,
                    "{}| {}{}",
                    " ".repeat(5),
                    " ".repeat(found.column() - 1),
                    "^"
                )?;
                write!(f, "   = help: Try using '{}' instead!", expected)
            }
            ParserError::UnexpectedEndOfFile {
                expected,
                last_token,
            } => {
                write!(
                    f,
                    "Expected '{}' at {}:{}, but reached end of file",
                    expected,
                    last_token.row(),
                    last_token.column()
                )
            }
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::None => write!(f, "none"),
            Type::String => write!(f, "string"),
            Type::Boolean => write!(f, "bool"),
            Type::Integer => write!(f, "int"),
            Type::Float => write!(f, "float"),
            Type::Char => write!(f, "char"),
            Type::Array(inner) => write!(f, "[{}]", inner),
            Type::Vec(inner) => write!(f, "[{}]", inner),
            Type::Tuple(types) => {
                let items: Vec<String> = types.iter().map(|t| t.to_string()).collect();
                write!(f, "({})", items.join(", "))
            }
        }
    }
}

impl fmt::Display for BinaryOperation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BinaryOperation::Add => write!(f, "+"),
            BinaryOperation::Subtract => write!(f, "-"),
            BinaryOperation::Multiply => write!(f, "*"),
            BinaryOperation::Divide => write!(f, "/"),
            BinaryOperation::Modulo => write!(f, "%"),
            BinaryOperation::Power => write!(f, "**"),

            BinaryOperation::Equal => write!(f, "=="),
            BinaryOperation::NotEqual => write!(f, "!="),
            BinaryOperation::LessThan => write!(f, "<"),
            BinaryOperation::LessThanOrEqual => write!(f, "<="),
            BinaryOperation::GreaterThan => write!(f, ">"),
            BinaryOperation::GreaterThanOrEqual => write!(f, ">="),

            BinaryOperation::And => write!(f, "&&"),
            BinaryOperation::Or => write!(f, "||"),
        }
    }
}

impl fmt::Display for Expression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expression::Variable(v) => write!(f, "variable:{}", v),
            Expression::String(s) => write!(f, "string:{}", s),
            Expression::Boolean(b) => write!(f, "boolean:{}", b),
            Expression::Integer(i) => write!(f, "integer:{}", i),
            Expression::Float(fl) => write!(f, "float:{}", fl),
            Expression::Char(c) => write!(f, "char:{}", c),
            Expression::Range {
                start,
                end,
                inclusive,
            } => {
                let arrow = if *inclusive { "->=" } else { "->" };
                write!(f, "range:{}{}{}", start, arrow, end)
            }
            Expression::Array(arr) => {
                let elements: Vec<String> = arr.iter().map(|expr| expr.to_string()).collect();
                write!(f, "array: [{}]", elements.join(", "))
            }
            Expression::IndexAcess { object, index } => {
                write!(
                    f,
                    "{}[{}]",
                    object.as_ref().to_string(),
                    index.as_ref().to_string()
                )
            }
            Expression::Vector(vec) => {
                let elements: Vec<String> = vec.iter().map(|expr| expr.to_string()).collect();
                write!(f, "vec: [{}]", elements.join(", "))
            }
            Expression::Tuple(tup) => {
                let elements: Vec<String> = tup.iter().map(|expr| expr.to_string()).collect();
                write!(f, "tuple: ({})", elements.join(", "))
            }
            Expression::Operation {
                left,
                operator,
                right,
            } => write!(f, "operation: ({}) {} ({})", left, operator, right),
            Expression::FunctionCall { name, arguments } => {
                let params: Vec<String> = arguments.iter().map(|expr| expr.to_string()).collect();
                write!(f, "func call: {}({})", name, params.join(", "))
            }
            Expression::UnaryOperation { operator, operand } => {
                write!(f, "operation ({:?}), operand {}", operator, operand)
            }
        }
    }
}
