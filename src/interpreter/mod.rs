use crate::parser::{BinaryOperation, Expression, Parameter, Statement, Type, UnaryOperation};
use core::fmt;
use std::collections::{HashMap, HashSet};

#[derive(Debug)]
enum ControlContext {
    None,
    Break,
    Continue,
    Return(Value),
}

#[derive(Clone)]
struct Function {
    name: String,
    parameters: Vec<Parameter>,
    return_type: Option<Type>,
    body: Vec<Statement>,
}

pub struct Interpreter {
    scopes: Vec<HashMap<String, Variable>>,
    functions: HashMap<String, Function>,
    builtins: HashSet<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Integer(i64),
    String(String),
    Boolean(bool),
    Float(f64),
    Char(char),
    Array(Vec<Value>),
    Vector(Vec<Value>),
    Range {
        start: i64,
        end: i64,
        inclusive: bool,
    },
    Null,
}

#[derive(Clone)]
struct Variable {
    value: Value,
    is_mutable: bool,
    declared_type: Option<Type>,
}

impl Variable {
    fn new(value: Value, is_mutable: bool, declared_type: Option<Type>) -> Self {
        Variable {
            value,
            is_mutable,
            declared_type,
        }
    }
}

impl Interpreter {
    pub fn new() -> Self {
        let mut scopes = Vec::new();
        scopes.push(HashMap::new());
        let mut builtins = HashSet::new();

        Interpreter {
            scopes,
            functions: HashMap::new(),
            builtins: builtins,
        }
    }

    pub fn interpret(&mut self, statements: Vec<Statement>) -> Result<(), String> {
        self.load_builtins_functions();
        for stmt in statements {
            self.execute_statement(stmt)?;
        }
        Ok(())
    }

    fn get_variable(&self, name: &str) -> Option<&Variable> {
        for scope in self.scopes.iter().rev() {
            if let Some(var) = scope.get(name) {
                return Some(var);
            }
        }
        None
    }

    fn get_variable_mut(&mut self, name: &str) -> Option<&mut Variable> {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(var) = scope.get_mut(name) {
                return Some(var);
            }
        }
        None
    }

    fn get_function_mut(&mut self, func_name: &str) -> Option<&mut Function> {
        if let Some(f) = self.functions.get_mut(func_name) {
            return Some(f);
        }
        None
    }

    fn insert_variable(&mut self, name: String, var: Variable) {
        if let Some(current_scope) = self.scopes.last_mut() {
            current_scope.insert(name, var);
        }
    }

    fn var_exists_in_current_scope(&mut self, name: &str) -> bool {
        if let Some(current_scope) = self.scopes.last_mut() {
            current_scope.contains_key(name)
        } else {
            false
        }
    }

    fn var_exists(&self, name: &str) -> bool {
        self.scopes
            .iter()
            .rev()
            .any(|scope| scope.contains_key(name))
    }

    fn update_variable(&mut self, name: &str, new_variable: Variable) -> Result<(), String> {
        for scope in self.scopes.iter_mut().rev() {
            if scope.contains_key(name) {
                scope.insert(name.to_string(), new_variable);
                return Ok(());
            }
        }
        Err(format!("Variable '{}' not found", name))
    }
}

// Statements
impl Interpreter {
    fn execute_statement(&mut self, statement: Statement) -> Result<ControlContext, String> {
        match statement {
            Statement::Declaration {
                var_is_mutable,
                var_name,
                var_type,
                var_value,
            } => {
                if self.var_exists_in_current_scope(&var_name) {
                    return Err("Variable already exists".to_string());
                }

                let mut computed_value = self.evaluate_expression(var_value)?;

                if let Some(Type::Vec(_)) = &var_type {
                    if let Value::Array(elements) = computed_value {
                        computed_value = Value::Vector(elements);
                    }
                }

                if let Some(declared_type) = &var_type {
                    if !self.types_matches(declared_type, &computed_value) {
                        return Err(format!(
                            "Variable '{}' declared as {:?} but assigned as {:?}",
                            var_name, declared_type, computed_value
                        ));
                    }
                }

                let variable = Variable::new(computed_value, var_is_mutable, var_type);
                self.insert_variable(var_name, variable);
                Ok(ControlContext::None)
            }
            Statement::Assignment {
                var_target,
                var_value,
            } => {
                let new_value = self.evaluate_expression(var_value)?;

                let (is_mutable, declared_type) = {
                    let var_info = self
                        .get_variable(&var_target)
                        .ok_or(format!("Variable not found {}", var_target))?;
                    (var_info.is_mutable, var_info.declared_type.clone())
                };

                if !is_mutable {
                    return Err(format!(
                        "Cannot assign twice to immutable variable '{}'",
                        var_target
                    ));
                }

                if let Some(declared_type) = &declared_type {
                    if !self.types_matches(declared_type, &new_value) {
                        return Err(format!(
                            "Cannot assign {:?} to variable '{}' of type {:?}",
                            new_value, var_target, declared_type
                        ));
                    }
                }

                let var_info = self.get_variable_mut(&var_target).unwrap();
                var_info.value = new_value;
                Ok(ControlContext::None)
            }
            Statement::ExpressionStatement(expr) => {
                self.evaluate_expression(expr)?;
                Ok(ControlContext::None)
            }
            Statement::Return { value } => {
                let result = if let Some(expr) = value {
                    self.evaluate_expression(expr)?
                } else {
                    Value::Null
                };

                Ok(ControlContext::Return(result))
            }
            Statement::If {
                condition,
                then_block,
                else_block,
            } => {
                let condition_value: Value = self.evaluate_expression(condition)?;

                match condition_value {
                    Value::Boolean(true) => {
                        for stmt in then_block {
                            match self.execute_statement(stmt)? {
                                ControlContext::None => continue,
                                other => return Ok(other),
                            }
                        }
                    }
                    Value::Boolean(false) => {
                        if let Some(else_stmts) = else_block {
                            for stmt in else_stmts {
                                match self.execute_statement(stmt)? {
                                    ControlContext::None => continue,
                                    other => return Ok(other),
                                }
                            }
                        }
                    }
                    _ => return Err("If condition must be boolean".to_string()),
                }
                Ok(ControlContext::None)
            }
            Statement::While {
                condition,
                while_block,
            } => {
                loop {
                    let condition_value = self.evaluate_expression(condition.clone())?;
                    if !matches!(condition_value, Value::Boolean(true)) {
                        break;
                    }

                    for stmt in &while_block {
                        match self.execute_statement(stmt.clone())? {
                            ControlContext::Break => return Ok(ControlContext::None),
                            ControlContext::Continue => break,
                            ControlContext::Return(val) => return Ok(ControlContext::Return(val)),
                            ControlContext::None => continue,
                        }
                    }
                }
                Ok(ControlContext::None)
            }
            Statement::For {
                variable,
                iterable,
                for_block,
                for_scope,
                var_type,
            } => {
                let range_expr = self.evaluate_expression(iterable)?;

                let (start, end, inclusive) = match range_expr {
                    Value::Range {
                        start,
                        end,
                        inclusive,
                    } => (start, end, inclusive),
                    _ => return Err("For loop requires a range".to_string()),
                };

                self.scopes.push(HashMap::new());

                let range_values: Vec<i64> = if inclusive {
                    (start..=end).collect()
                } else {
                    (start..end).collect()
                };

                for i in range_values {
                    let loop_var = Variable::new(Value::Integer(i), true, Some(Type::Integer));

                    if for_scope {
                        self.insert_variable(variable.clone(), loop_var);
                    } else {
                        if !self.var_exists(&variable) {
                            return Err(format!("Variable '{}' not found", variable));
                        }
                        if let Some(var) = self.get_variable(&variable) {
                            if var.is_mutable {
                                self.update_variable(&variable, loop_var)?;
                            } else {
                                return Err(format!(
                                    "Cannot assign twice to immutable variable '{}'",
                                    variable
                                ));
                            }
                        };
                    }

                    for stmt in &for_block {
                        match self.execute_statement(stmt.clone())? {
                            ControlContext::Break => {
                                self.scopes.pop();
                                return Ok(ControlContext::None);
                            }
                            ControlContext::Continue => break,
                            ControlContext::Return(val) => {
                                self.scopes.pop();
                                return Ok(ControlContext::Return(val));
                            }
                            ControlContext::None => continue,
                        }
                    }
                }

                if for_scope {
                    self.scopes.pop();
                }

                Ok(ControlContext::None)
            }
            Statement::Function {
                name,
                parameters,
                return_type,
                body,
            } => {
                if self.functions.contains_key(&name) {
                    return Err("Function already exists".to_string());
                }

                let function: Function = Function {
                    name: name.clone(),
                    parameters,
                    return_type,
                    body,
                };

                self.functions.insert(name, function);
                Ok(ControlContext::None)
            }
            Statement::Break => Ok(ControlContext::Break),
            Statement::Continue => Ok(ControlContext::Continue),
            _ => Err("not implemented yet".to_string()),
        }
    }
}

impl Interpreter {
    fn evaluate_expression(&mut self, expr: Expression) -> Result<Value, String> {
        match expr {
            Expression::Variable(name) => self
                .get_variable(&name)
                .map(|var| var.value.clone())
                .ok_or("Variable not found".to_string()),
            Expression::String(s) => Ok(Value::String(s)),
            Expression::Boolean(b) => Ok(Value::Boolean(b)),
            Expression::Integer(i) => Ok(Value::Integer(i)),
            Expression::Float(fl) => Ok(Value::Float(fl)),
            Expression::Char(c) => Ok(Value::Char(c)),
            Expression::UnaryOperation { operator, operand } => {
                let value = self.evaluate_expression(*operand)?;
                match operator {
                    UnaryOperation::Minus => match value {
                        Value::Integer(n) => Ok(Value::Integer(-n)),
                        Value::Float(f) => Ok(Value::Float(-f)),
                        _ => Err("Cannot negate this type".to_string()),
                    },
                    UnaryOperation::Plus => match value {
                        Value::Integer(n) => Ok(Value::Integer(n)),
                        Value::Float(f) => Ok(Value::Float(f)),
                        _ => Err("Cannot apply unary plus to this type".to_string()),
                    },
                    UnaryOperation::Not => match value {
                        Value::Boolean(b) => Ok(Value::Boolean(!b)),
                        _ => Err("Cannot negate non-boolean".to_string()),
                    },
                }
            }
            Expression::IndexAcess { object, index } => match object.as_ref() {
                Expression::Variable(var_name) => {
                    if self.var_exists(&var_name) {
                        let index_value = self.evaluate_expression(*index)?;
                        if let Some(var) = self.get_variable_mut(&var_name).cloned() {
                            match &var.value {
                                Value::Array(arr) => {
                                    let idx = self.convert_to_index(index_value)?;
                                    if idx < arr.len() {
                                        Ok(arr[idx].clone())
                                    } else {
                                        Err(format!(
                                            "Index {} out of bounds for array '{}' (length {})",
                                            idx,
                                            var_name,
                                            arr.len()
                                        ))
                                    }
                                }
                                Value::Vector(vec) => {
                                    let idx = self.convert_to_index(index_value)?;
                                    if idx < vec.len() {
                                        Ok(vec[idx].clone())
                                    } else {
                                        Err(format!(
                                            "Index {} out of bounds for vector '{}' (length {})",
                                            idx,
                                            var_name,
                                            vec.len()
                                        ))
                                    }
                                }
                                _ => Err(format!(
                                    "Variable '{}' is not an array or vector, it's a {:?}",
                                    var_name, var.value
                                )),
                            }
                        } else {
                            Err(format!(
                                "Variable '{}' not found in current scope",
                                var_name
                            ))
                        }
                    } else {
                        Err(format!("Variable '{}' is not defined", var_name))
                    }
                }
                _ => Err(
                    "Array indexing only works on variables (e.g., arr[0], not (expr)[0])"
                        .to_string(),
                ),
            },
            Expression::Vector(exprs) => {
                let mut values = Vec::new();

                for expr in exprs {
                    let value = self.evaluate_expression(expr)?;
                    values.push(value);
                }

                Ok(Value::Vector(values))
            }
            Expression::Array(exprs) => {
                let mut values: Vec<Value> = Vec::new();

                for expr in exprs {
                    let value = self.evaluate_expression(expr)?;
                    values.push(value);
                }

                Ok(Value::Array(values))
            }
            Expression::Operation {
                left,
                operator,
                right,
            } => {
                let left_val: Value = self.evaluate_expression(*left)?;
                let right_val: Value = self.evaluate_expression(*right)?;
                return self.evaluate_operation(left_val, operator, right_val);
            }
            Expression::Range {
                start,
                end,
                inclusive,
            } => Ok(Value::Range {
                start,
                end,
                inclusive,
            }),
            Expression::FunctionCall { name, arguments } => {
                let mut args_values = Vec::new();

                for arg in arguments {
                    args_values.push(self.evaluate_expression(arg)?);
                }

                if self.is_builtin_function(&name) {
                    self.call_builtin_function(&name, &args_values)
                } else {
                    self.call_function(&name, args_values)
                }
            }
            _ => Err("Expression not implemented".to_string()),
        }
    }

    fn evaluate_operation(
        &mut self,
        left: Value,
        op: BinaryOperation,
        right: Value,
    ) -> Result<Value, String> {
        match op {
            BinaryOperation::Add => match (left, right) {
                (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(a + b)),
                (Value::Integer(a), Value::String(b)) => Ok(Value::String(a.to_string() + &b)),
                (Value::Float(a), Value::Integer(b)) => Ok(Value::Float(a + b as f64)),
                (Value::Integer(a), Value::Float(b)) => Ok(Value::Float(a as f64 + b)),
                (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
                (Value::String(a), Value::String(b)) => Ok(Value::String(a + &b)), // legal?
                _ => Err("Cannot add these types".to_string()),
            },
            BinaryOperation::Subtract => match (left, right) {
                (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(a - b)),
                _ => Err("Cannot subtract these types".to_string()),
            },
            BinaryOperation::Multiply => match (left, right) {
                (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(a * b)),
                (Value::Integer(a), Value::Float(b)) => Ok(Value::Float(a as f64 * b)),
                (Value::Float(a), Value::Integer(b)) => Ok(Value::Float(a * b as f64)),
                (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
                _ => Err("Cannot multiply these types".to_string()),
            },
            BinaryOperation::Divide => match (left, right) {
                (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(a / b)),
                _ => Err("Cannot divide these types".to_string()),
            },
            BinaryOperation::Power => match (left, right) {
                (Value::Integer(a), Value::Integer(b)) => {
                    let base = a as f64;
                    let exp = b as f64;
                    Ok(Value::Integer(base.powf(exp) as i64))
                }
                (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a.powf(b))),
                (Value::Integer(a), Value::Float(b)) => {
                    let base = a as f64;
                    Ok(Value::Float(base.powf(b)))
                }
                (Value::Float(a), Value::Integer(b)) => {
                    let base = b as f64;
                    Ok(Value::Float(a.powf(base)))
                }

                _ => Err("Cannot power these types".to_string()),
            },
            BinaryOperation::Equal => Ok(Value::Boolean(left == right)),
            BinaryOperation::NotEqual => Ok(Value::Boolean(left != right)),
            BinaryOperation::LessThan => match (left, right) {
                (Value::Integer(a), Value::Integer(b)) => Ok(Value::Boolean(a < b)),
                (Value::String(a), Value::String(b)) => Ok(Value::Boolean(a < b)),
                _ => Err("Cannot compare these types".to_string()),
            },
            BinaryOperation::LessThanOrEqual => match (left, right) {
                (Value::Integer(a), Value::Integer(b)) => Ok(Value::Boolean(a <= b)),
                (Value::String(a), Value::String(b)) => Ok(Value::Boolean(a <= b)),
                _ => Err("Cannot compare these types".to_string()),
            },
            BinaryOperation::GreaterThan => match (left, right) {
                (Value::Integer(a), Value::Integer(b)) => Ok(Value::Boolean(a > b)),
                (Value::String(a), Value::String(b)) => Ok(Value::Boolean(a >= b)),
                _ => Err("Cannot compare these types".to_string()),
            },
            BinaryOperation::GreaterThanOrEqual => match (left, right) {
                (Value::Integer(a), Value::Integer(b)) => Ok(Value::Boolean(a >= b)),
                (Value::String(a), Value::String(b)) => Ok(Value::Boolean(a >= b)),
                _ => Err("Cannot compare these types".to_string()),
            },
            BinaryOperation::And => match (left, right) {
                (Value::Boolean(a), Value::Boolean(b)) => Ok(Value::Boolean(a && b)),
                _ => Err("Cannot compare these types".to_string()),
            },
            BinaryOperation::Or => match (left, right) {
                (Value::Boolean(a), Value::Boolean(b)) => Ok(Value::Boolean(a || b)),
                _ => Err("Cannot compare these types".to_string()),
            },
            _ => Err("Not implemented yet.".to_string()),
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::String(s) => write!(f, "{}", s),
            Value::Integer(i) => write!(f, "{}", i),
            Value::Boolean(b) => write!(f, "{}", b),
            Value::Float(fl) => write!(f, "{}", fl),
            _ => write!(f, "Unkown value"),
        }
    }
}

//Functions Handlers
impl Interpreter {
    fn load_builtins_functions(&mut self) {
        self.builtins.insert("print".to_string());
        self.builtins.insert("time".to_string());
        self.builtins.insert("rfile".to_string());
        self.builtins.insert("fargs".to_string());
    }

    fn convert_to_index(&mut self, index_value: Value) -> Result<usize, String> {
        match index_value {
            Value::Integer(i) => {
                if i < 0 {
                    Err(format!("Array index cannot be negative: {}", i))
                } else {
                    Ok(i as usize)
                }
            }
            _ => Err(format!(
                "Array index must be an integer, got {:?}",
                index_value
            )),
        }
    }

    fn is_builtin_function(&self, name: &str) -> bool {
        self.builtins.contains(name)
    }

    fn call_builtin_function(&self, name: &str, args: &Vec<Value>) -> Result<Value, String> {
        match name {
            "rfile" => {
                if args.len() != 1 {
                    return Err("read_file expects 1 argument".into());
                };

                if let Value::String(path) = &args[0] {
                    match std::fs::read_to_string(path) {
                        Ok(content) => Ok(Value::String(content)),
                        Err(e) => Err(format!("Failed to read file: {}", e)),
                    }
                } else {
                    Err("read_file expects string argument".into())
                }
            }
            "print" => {
                for arg in args {
                    println!("{}", arg)
                }
                Ok(Value::Integer(0))
            }
            "fargs" => {
                if args.is_empty() {
                    return Err("fargs() needs at least one argument".to_string());
                }

                let format_str = match &args[0] {
                    Value::String(s) => s,
                    _ => return Err("First argument must be a string".to_string()),
                };

                let mut result = format_str.clone();

                for (_i, arg) in args[1..].iter().enumerate() {
                    result = result.replacen("{}", &format!("{}", arg), 1);
                }

                Ok(Value::String(result))
            }
            "time" => {
                use std::time::{SystemTime, UNIX_EPOCH};
                let time_unit = if args.len() >= 1 {
                    match &args[0] {
                        Value::String(s) => s.as_str(),
                        _ => "ms",
                    }
                } else {
                    "ms"
                };

                let timestamp = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_millis() as i64;

                let result = match time_unit {
                    "ms" | "milli" => timestamp,
                    "s" | "sec" | "second" | "seconds" => timestamp / 1000,
                    "m" | "min" | "minute" | "minutes" => timestamp / (1000 * 60),
                    "h" | "hour" | "hours" => timestamp / (1000 * 60 * 60),
                    _ => return Err(format!("Unkown time unit: '{}'", time_unit)),
                };

                Ok(Value::Integer(result))
            }
            "len" => {
                if args.len() != 1 {
                    return Err("len() takes exactly one argument".to_string());
                }
                match &args[0] {
                    Value::String(s) => Ok(Value::Integer(s.len() as i64)),
                    _ => Err("len() only works on strings".to_string()),
                }
            }
            _ => Err(format!("Unknown function: {}", name)),
        }
    }

    fn types_matches(&self, param_type: &Type, value: &Value) -> bool {
        match (param_type, value) {
            (Type::Integer, Value::Integer(_)) => true,
            (Type::String, Value::String(_)) => true,
            (Type::Boolean, Value::Boolean(_)) => true,
            (Type::Float, Value::Float(_)) => true,
            (Type::None, Value::Null) => true,
            (Type::Array(expected_inner), Value::Array(elements)) => {
                for element in elements {
                    if !self.types_matches(&expected_inner, element) {
                        return false;
                    };
                }
                true
            }
            (Type::Vec(expected_inner), Value::Vector(elements)) => {
                if **expected_inner == Type::None {
                    return true;
                } else {
                    for element in elements {
                        if !self.types_matches(&expected_inner, element) {
                            return false;
                        }
                    }
                    true
                }
            }
            _ => false,
        }
    }

    fn call_function(&mut self, name: &str, args: Vec<Value>) -> Result<Value, String> {
        let (func_params, func_body, func_return_type) = {
            let func = self
                .functions
                .get(name)
                .ok_or_else(|| format!("Function '{}' not defined", name))?;
            (
                func.parameters.clone(),
                func.body.clone(),
                func.return_type.clone(),
            )
        };

        if args.len() != func_params.len() {
            return Err(format!(
                "Function '{}' expects {} arguments",
                name,
                func_params.len()
            ));
        }

        self.scopes.push(HashMap::new());

        for (param, arg) in func_params.iter().zip(args.iter()) {
            if !self.types_matches(&param.param_type, arg) {
                self.scopes.pop();
                return Err(format!("Type mismatch for parameter '{}'", param.name));
            }

            let variable = Variable::new(arg.clone(), false, Some(param.param_type.clone()));
            self.insert_variable(param.name.clone(), variable);
        }

        let mut return_value = Value::Null;
        for stmt in func_body {
            match self.execute_statement(stmt)? {
                ControlContext::Return(val) => {
                    return_value = val;
                    break;
                }
                ControlContext::Break | ControlContext::Continue => {
                    self.scopes.pop();
                    return Err("Break/Continue outside of loop".to_string());
                }
                ControlContext::None => continue,
            }
        }

        if let Some(return_type) = &func_return_type {
            if !self.types_matches(return_type, &return_value) {
                self.scopes.pop();
                return Err(format!(
                    "Function '{}' expects return type {:?}, got {:?}",
                    name, return_type, return_value
                ));
            }
        }

        self.scopes.pop();
        Ok(return_value)
    }
}
