use std::collections::HashMap;
use std::env;
use std::fs;
use std::process;

#[derive(Clone, Debug, PartialEq)]
enum TokenKind {
    Identifier(String), Number(f64), String(String),
    LeftParen, RightParen, Colon, Dot, Comma, Plus, Minus, Star, Slash,
    Equal, EqualEqual, BangEqual, Greater, GreaterEqual, Less, LessEqual,
    Newline, Eof,
}
#[derive(Clone, Debug)]
struct Token { kind: TokenKind, line: usize, column: usize }
struct Lexer { chars: Vec<char>, pos: usize, line: usize, column: usize, tokens: Vec<Token> }

impl Lexer {
    fn new(source: &str) -> Self {
        Self { chars: source.chars().collect(), pos: 0, line: 1, column: 1, tokens: Vec::new() }
    }
    fn current(&self) -> char { self.chars.get(self.pos).copied().unwrap_or('\0') }
    fn peek(&self) -> char { self.chars.get(self.pos + 1).copied().unwrap_or('\0') }
    fn advance(&mut self) -> char {
        let ch = self.current();
        if ch != '\0' {
            self.pos += 1;
            if ch == '\n' { self.line += 1; self.column = 1; } else { self.column += 1; }
        }
        ch
    }
    fn add(&mut self, kind: TokenKind, line: usize, column: usize) {
        self.tokens.push(Token { kind, line, column });
    }
    fn scan(mut self) -> Result<Vec<Token>, String> {
        while self.current() != '\0' {
            let ch = self.current();
            let line = self.line;
            let column = self.column;
            match ch {
                ' ' | '\t' | '\r' => { self.advance(); }
                '\n' => { self.advance(); self.add(TokenKind::Newline, line, column); }
                '#' => { while self.current() != '\n' && self.current() != '\0' { self.advance(); } }
                '/' if self.peek() == '/' => {
                    while self.current() != '\n' && self.current() != '\0' { self.advance(); }
                }
                '(' => { self.advance(); self.add(TokenKind::LeftParen, line, column); }
                ')' => { self.advance(); self.add(TokenKind::RightParen, line, column); }
                ',' => { self.advance(); self.add(TokenKind::Comma, line, column); }
                ':' => { self.advance(); self.add(TokenKind::Colon, line, column); }
                '.' => { self.advance(); self.add(TokenKind::Dot, line, column); }
                '+' => { self.advance(); self.add(TokenKind::Plus, line, column); }
                '-' => { self.advance(); self.add(TokenKind::Minus, line, column); }
                '*' => { self.advance(); self.add(TokenKind::Star, line, column); }
                '/' => { self.advance(); self.add(TokenKind::Slash, line, column); }
                '=' => {
                    self.advance();
                    let kind = if self.current() == '=' { self.advance(); TokenKind::EqualEqual } else { TokenKind::Equal };
                    self.add(kind, line, column);
                }
                '!' if self.peek() == '=' => { self.advance(); self.advance(); self.add(TokenKind::BangEqual, line, column); }
                '>' => {
                    self.advance();
                    let kind = if self.current() == '=' { self.advance(); TokenKind::GreaterEqual } else { TokenKind::Greater };
                    self.add(kind, line, column);
                }
                '<' => {
                    self.advance();
                    let kind = if self.current() == '=' { self.advance(); TokenKind::LessEqual } else { TokenKind::Less };
                    self.add(kind, line, column);
                }
                '"' => {
                    self.advance();
                    let mut value = String::new();
                    let mut closed = false;
                    while self.current() != '\0' && self.current() != '\n' {
                        if self.current() == '"' { self.advance(); closed = true; break; }
                        if self.current() == '\\' {
                            self.advance();
                            let escaped = self.advance();
                            match escaped {
                                'n' => value.push('\n'), 't' => value.push('\t'),
                                '"' => value.push('"'), '\\' => value.push('\\'),
                                other => { value.push('\\'); value.push(other); }
                            }
                        } else { value.push(self.advance()); }
                    }
                    if !closed { return Err(format!("{}:{}: unterminated string", line, column)); }
                    self.add(TokenKind::String(value), line, column);
                }
                c if c.is_ascii_digit() => {
                    let mut number = String::new();
                    while self.current().is_ascii_digit() { number.push(self.advance()); }
                    if self.current() == '.' && self.peek().is_ascii_digit() {
                        number.push(self.advance());
                        while self.current().is_ascii_digit() { number.push(self.advance()); }
                    }
                    let value = number.parse::<f64>().map_err(|_| format!("{}:{}: invalid number", line, column))?;
                    self.add(TokenKind::Number(value), line, column);
                }
                c if c.is_ascii_alphabetic() || c == '_' => {
                    let mut name = String::new();
                    while self.current().is_ascii_alphanumeric() || self.current() == '_' { name.push(self.advance()); }
                    self.add(TokenKind::Identifier(name), line, column);
                }
                other => return Err(format!("{}:{}: unexpected character '{}'", line, column, other)),
            }
        }
        self.add(TokenKind::Eof, self.line, self.column);
        Ok(self.tokens)
    }
}

#[derive(Clone, Debug)]
enum Expr {
    Number(f64), String(String), Bool(bool), Variable(String), Call(String, Vec<Expr>),
    Binary(Box<Expr>, TokenKind, Box<Expr>),
}
#[derive(Clone, Debug)]
enum Stmt {
    Let(String, Expr, bool), Assign(String, Expr), Print(Expr),
    If(Expr, Vec<Stmt>, Vec<Stmt>), While(Expr, Vec<Stmt>), For(String, Expr, Expr, Vec<Stmt>), When(Expr, String, Vec<Stmt>),
    Function(String, Vec<String>, Vec<Stmt>), Call(String, Vec<Expr>), Return(Expr),
}

struct Parser { tokens: Vec<Token>, pos: usize }
impl Parser {
    fn new(tokens: Vec<Token>) -> Self { Self { tokens, pos: 0 } }
    fn current(&self) -> &Token { &self.tokens[self.pos] }
    fn advance(&mut self) -> Token {
        let token = self.current().clone();
        if !matches!(&token.kind, TokenKind::Eof) { self.pos += 1; }
        token
    }
    fn skip_newlines(&mut self) { while matches!(&self.current().kind, TokenKind::Newline) { self.advance(); } }
    fn keyword(&self, word: &str) -> bool {
        matches!(&self.current().kind, TokenKind::Identifier(name) if name == word)
    }
    fn expect_keyword(&mut self, word: &str) -> Result<(), String> {
        if self.keyword(word) { self.advance(); Ok(()) } else { Err(self.error(&format!("expected '{}'", word))) }
    }
    fn expect(&mut self, expected: TokenKind, description: &str) -> Result<(), String> {
        if self.current().kind == expected { self.advance(); Ok(()) } else { Err(self.error(&format!("expected {}", description))) }
    }
    fn error(&self, message: &str) -> String {
        format!("{}:{}: {}", self.current().line, self.current().column, message)
    }
    fn parse(mut self) -> Result<Vec<Stmt>, String> {
        self.skip_newlines();
        let mut statements = Vec::new();
        while !matches!(&self.current().kind, TokenKind::Eof) {
            statements.push(self.statement()?);
            self.skip_newlines();
        }
        Ok(statements)
    }
    fn block(&mut self, stops: &[&str]) -> Result<Vec<Stmt>, String> {
        self.skip_newlines();
        let mut statements = Vec::new();
        loop {
            if matches!(&self.current().kind, TokenKind::Eof) { return Err(self.error("expected 'end' before end of file")); }
            if stops.iter().any(|word| self.keyword(word)) { break; }
            statements.push(self.statement()?);
            self.skip_newlines();
        }
        Ok(statements)
    }
    fn statement(&mut self) -> Result<Stmt, String> {
        if self.keyword("var") || self.keyword("const") {
            let mutable = self.keyword("var");
            self.advance();
            let name = match self.advance().kind {
                TokenKind::Identifier(name) => name,
                _ => return Err(self.error("expected a variable name")),
            };
            self.expect(TokenKind::Equal, "'=' after variable name")?;
            return Ok(Stmt::Let(name, self.expression(1)?, mutable));
        }
        if self.keyword("return") {
            self.advance();
            return Ok(Stmt::Return(self.expression(1)?));
        }
        if self.keyword("print") {
            self.advance();
            self.expect(TokenKind::LeftParen, "'(' after print")?;
            let value = self.expression(1)?;
            self.expect(TokenKind::RightParen, "')' after print value")?;
            return Ok(Stmt::Print(value));
        }
        if self.keyword("for") {
            self.advance();
            let name = match self.advance().kind {
                TokenKind::Identifier(name) => name,
                _ => return Err(self.error("expected a loop variable after 'for'")),
            };
            self.expect_keyword("in")?;
            self.expect_keyword("Range")?;
            self.expect(TokenKind::LeftParen, "'(' after Range")?;
            let start = self.expression(1)?;
            self.expect(TokenKind::Comma, "',' between range bounds")?;
            let end = self.expression(1)?;
            self.expect(TokenKind::RightParen, "')' after range bounds")?;
            let body = self.block(&["end"])?;
            self.expect_keyword("end")?;
            return Ok(Stmt::For(name, start, end, body));
        }
        if self.keyword("while") {
            self.advance();
            self.expect(TokenKind::LeftParen, "'(' after while")?;
            let condition = self.expression(1)?;
            self.expect(TokenKind::RightParen, "')' after while condition")?;
            let body = self.block(&["end"])?;
            self.expect_keyword("end")?;
            return Ok(Stmt::While(condition, body));
        }
        if self.keyword("if") {
            self.advance();
            self.expect(TokenKind::LeftParen, "'(' after if")?;
            let condition = self.expression(1)?;
            self.expect(TokenKind::RightParen, "')' after condition")?;
            let then_branch = self.block(&["else", "end"])?;
            let else_branch = if self.keyword("else") {
                self.advance();
                self.block(&["end"])?
            } else { Vec::new() };
            self.expect_keyword("end")?;
            return Ok(Stmt::If(condition, then_branch, else_branch));
        }
        if self.keyword("function") {
            self.advance();
            let name = match self.advance().kind {
                TokenKind::Identifier(name) => name,
                _ => return Err(self.error("expected a function name")),
            };
            self.expect(TokenKind::LeftParen, "'(' after function name")?;
            let mut parameters = Vec::new();
            if !matches!(&self.current().kind, TokenKind::RightParen) {
                loop {
                    match self.advance().kind {
                        TokenKind::Identifier(parameter) => parameters.push(parameter),
                        _ => return Err(self.error("expected a parameter name")),
                    }
                    if matches!(&self.current().kind, TokenKind::RightParen) { break; }
                    self.expect(TokenKind::Comma, "',' between parameters")?;
                }
            }
            self.expect(TokenKind::RightParen, "')' after parameters")?;
            let body = self.block(&["end"])?;
            self.expect_keyword("end")?;
            return Ok(Stmt::Function(name, parameters, body));
        }
        if self.keyword("when") {
            self.advance();
            self.expect(TokenKind::LeftParen, "'(' after when")?;
            let target = self.expression(1)?;
            self.expect(TokenKind::RightParen, "')' after event target")?;
            self.expect(TokenKind::Colon, "':' before event name")?;
            let event = match self.advance().kind {
                TokenKind::Identifier(name) => name,
                _ => return Err(self.error("expected an event name after ':'")),
            };
            let body = self.block(&["end"])?;
            self.expect_keyword("end")?;
            return Ok(Stmt::When(target, event, body));
        }
        if let TokenKind::Identifier(name) = self.current().kind.clone() {
            if matches!(self.tokens.get(self.pos + 1).map(|t| &t.kind), Some(TokenKind::Equal)) {
                self.advance();
                self.advance();
                return Ok(Stmt::Assign(name, self.expression(1)?));
            }
            if matches!(self.tokens.get(self.pos + 1).map(|t| &t.kind), Some(TokenKind::LeftParen)) {
                self.advance();
                self.advance();
                let mut arguments = Vec::new();
                if !matches!(&self.current().kind, TokenKind::RightParen) {
                    loop {
                        arguments.push(self.expression(1)?);
                        if matches!(&self.current().kind, TokenKind::RightParen) { break; }
                        self.expect(TokenKind::Comma, "',' between arguments")?;
                    }
                }
                self.expect(TokenKind::RightParen, "')' after arguments")?;
                return Ok(Stmt::Call(name, arguments));
            }
        }
        Err(self.error("expected a declaration, print, if, when, function, function call, or variable assignment"))
    }
    fn expression(&mut self, min_precedence: u8) -> Result<Expr, String> {
        let mut left = self.primary()?;
        loop {
            let (precedence, operator) = match &self.current().kind {
                TokenKind::EqualEqual | TokenKind::BangEqual => (1, self.current().kind.clone()),
                TokenKind::Greater | TokenKind::GreaterEqual | TokenKind::Less | TokenKind::LessEqual => (2, self.current().kind.clone()),
                TokenKind::Plus | TokenKind::Minus => (3, self.current().kind.clone()),
                TokenKind::Star | TokenKind::Slash => (4, self.current().kind.clone()),
                _ => break,
            };
            if precedence < min_precedence { break; }
            self.advance();
            let right = self.expression(precedence + 1)?;
            left = Expr::Binary(Box::new(left), operator, Box::new(right));
        }
        Ok(left)
    }
    fn primary(&mut self) -> Result<Expr, String> {
        let token = self.advance();
        match token.kind {
            TokenKind::Number(value) => Ok(Expr::Number(value)),
            TokenKind::String(value) => Ok(Expr::String(value)),
            TokenKind::Identifier(name) if name == "true" => Ok(Expr::Bool(true)),
            TokenKind::Identifier(name) if name == "false" => Ok(Expr::Bool(false)),
            TokenKind::Identifier(mut name) => {
                while matches!(&self.current().kind, TokenKind::Dot) {
                    self.advance();
                    match self.advance().kind {
                        TokenKind::Identifier(part) => { name.push('.'); name.push_str(&part); }
                        _ => return Err(self.error("expected a property name after '.'")),
                    }
                }
                if matches!(&self.current().kind, TokenKind::LeftParen) {
                    self.advance();
                    let mut arguments = Vec::new();
                    if !matches!(&self.current().kind, TokenKind::RightParen) {
                        loop {
                            arguments.push(self.expression(1)?);
                            if matches!(&self.current().kind, TokenKind::RightParen) { break; }
                            self.expect(TokenKind::Comma, "',' between arguments")?;
                        }
                    }
                    self.expect(TokenKind::RightParen, "')' after function arguments")?;
                    Ok(Expr::Call(name, arguments))
                } else {
                    Ok(Expr::Variable(name))
                }
            }
            TokenKind::LeftParen => {
                let value = self.expression(1)?;
                self.expect(TokenKind::RightParen, "')' after expression")?;
                Ok(value)
            }
            _ => Err(format!("{}:{}: expected an expression", token.line, token.column)),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Value { Number(f64), String(String), Bool(bool), None }
impl Value {
    fn display(&self) -> String {
        match self {
            Value::Number(n) if n.fract() == 0.0 => format!("{:.0}", n),
            Value::Number(n) => n.to_string(),
            Value::String(s) => s.clone(),
            Value::Bool(b) => b.to_string(),
            Value::None => "none".to_string(),
        }
    }
}

struct Runtime { variables: HashMap<String, Value>, constants: std::collections::HashSet<String>, functions: HashMap<String, (Vec<String>, Vec<Stmt>)>, output: Vec<String> }
impl Runtime {
    fn new() -> Self { Self { variables: HashMap::new(), constants: std::collections::HashSet::new(), functions: HashMap::new(), output: Vec::new() } }
    fn run(&mut self, statements: &[Stmt]) -> Result<(), String> {
        for statement in statements {
            if self.execute(statement)?.is_some() {
                return Err("'return' can only be used inside a function".to_string());
            }
        }
        Ok(())
    }
    fn run_function_body(&mut self, statements: &[Stmt]) -> Result<Option<Value>, String> {
        for statement in statements {
            if let Some(value) = self.execute(statement)? { return Ok(Some(value)); }
        }
        Ok(None)
    }
    fn execute(&mut self, statement: &Stmt) -> Result<Option<Value>, String> {
        match statement {
            Stmt::Let(name, expression, mutable) => {
                if self.variables.contains_key(name) { return Err(format!("variable '{}' is already declared", name)); }
                let value = self.evaluate(expression)?;
                self.variables.insert(name.clone(), value);
                if !mutable { self.constants.insert(name.clone()); }
            }
            Stmt::Assign(name, expression) => {
                if !self.variables.contains_key(name) { return Err(format!("undefined variable '{}'", name)); }
                if self.constants.contains(name) { return Err(format!("cannot assign to constant '{}'", name)); }
                let value = self.evaluate(expression)?;
                self.variables.insert(name.clone(), value);
            }
            Stmt::Print(expression) => self.output.push(self.evaluate(expression)?.display()),
            Stmt::If(condition, then_branch, else_branch) => {
                match self.evaluate(condition)? {
                    Value::Bool(true) => return self.run_function_body(then_branch),
                    Value::Bool(false) => return self.run_function_body(else_branch),
                    _ => return Err("if condition must evaluate to true or false".to_string()),
                }
            }
            Stmt::While(condition, body) => {
                loop {
                    match self.evaluate(condition)? {
                        Value::Bool(true) => {
                            if let Some(value) = self.run_function_body(body)? { return Ok(Some(value)); }
                        }
                        Value::Bool(false) => break,
                        _ => return Err("while condition must evaluate to true or false".to_string()),
                    }
                }
            }
            Stmt::For(name, start, end, body) => {
                let start_value = self.evaluate(start)?;
                let end_value = self.evaluate(end)?;
                let (Value::Number(start_number), Value::Number(end_number)) = (start_value, end_value) else {
                    return Err("Range bounds must be numbers".to_string());
                };
                if !start_number.is_finite() || !end_number.is_finite()
                    || start_number.fract() != 0.0 || end_number.fract() != 0.0
                    || start_number < i64::MIN as f64 || start_number >= -(i64::MIN as f64)
                    || end_number < i64::MIN as f64 || end_number >= -(i64::MIN as f64) {
                    return Err("Range bounds must be whole numbers within the supported integer range".to_string());
                }
                let start_integer = start_number as i64;
                let end_integer = end_number as i64;
                let count = end_integer.saturating_sub(start_integer);
                if count > 1_000_000 {
                    return Err("Range cannot contain more than 1,000,000 iterations".to_string());
                }
                let previous_value = self.variables.remove(name);
                let was_constant = self.constants.remove(name);
                for number in start_integer..end_integer {
                    self.variables.insert(name.clone(), Value::Number(number as f64));
                    if let Some(value) = self.run_function_body(body)? {
                        self.variables.remove(name);
                        if let Some(previous) = previous_value { self.variables.insert(name.clone(), previous); }
                        if was_constant { self.constants.insert(name.clone()); }
                        return Ok(Some(value));
                    }
                }
                self.variables.remove(name);
                if let Some(previous) = previous_value { self.variables.insert(name.clone(), previous); }
                if was_constant { self.constants.insert(name.clone()); }
            }
            Stmt::When(target, event, _body) => {
                self.output.push(format!("Registered event: ({}) : {}", describe(target), event));
            }
            Stmt::Function(name, parameters, body) => {
                if self.functions.contains_key(name) { return Err(format!("function '{}' is already declared", name)); }
                self.functions.insert(name.clone(), (parameters.clone(), body.clone()));
            }
            Stmt::Call(name, arguments) => {
                let (parameters, body) = self.functions.get(name).cloned()
                    .ok_or_else(|| format!("undefined function '{}'", name))?;
                if parameters.len() != arguments.len() {
                    return Err(format!("function '{}' expects {} argument(s), received {}", name, parameters.len(), arguments.len()));
                }
                let _value = self.call_function(name, arguments)?;
            }
            Stmt::Return(expression) => return Ok(Some(self.evaluate(expression)?)),
        }
        Ok(None)
    }
    fn call_function(&mut self, name: &str, arguments: &[Expr]) -> Result<Value, String> {
        let (parameters, body) = self.functions.get(name).cloned()
            .ok_or_else(|| format!("undefined function '{}'", name))?;
        if parameters.len() != arguments.len() {
            return Err(format!("function '{}' expects {} argument(s), received {}", name, parameters.len(), arguments.len()));
        }
        let mut values = Vec::with_capacity(arguments.len());
        for argument in arguments { values.push(self.evaluate(argument)?); }
        let previous_variables = std::mem::take(&mut self.variables);
        let previous_constants = std::mem::take(&mut self.constants);
        for (parameter, value) in parameters.iter().zip(values) {
            self.variables.insert(parameter.clone(), value);
        }
        let result = self.run_function_body(&body);
        self.variables = previous_variables;
        self.constants = previous_constants;
        Ok(result?.unwrap_or(Value::None))
    }
    fn evaluate(&mut self, expression: &Expr) -> Result<Value, String> {
        match expression {
            Expr::Number(n) => Ok(Value::Number(*n)),
            Expr::String(s) => Ok(Value::String(s.clone())),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Variable(name) => self.variables.get(name).cloned().ok_or_else(|| format!("undefined variable '{}'", name)),
            Expr::Call(name, arguments) => self.call_function(name, arguments),
            Expr::Binary(left, operator, right) => {
                let a = self.evaluate(left)?;
                let b = self.evaluate(right)?;
                match (operator, a, b) {
                    (TokenKind::Plus, Value::Number(x), Value::Number(y)) => Ok(Value::Number(x + y)),
                    (TokenKind::Minus, Value::Number(x), Value::Number(y)) => Ok(Value::Number(x - y)),
                    (TokenKind::Star, Value::Number(x), Value::Number(y)) => Ok(Value::Number(x * y)),
                    (TokenKind::Slash, Value::Number(_), Value::Number(y)) if y == 0.0 => Err("division by zero".to_string()),
                    (TokenKind::Slash, Value::Number(x), Value::Number(y)) => Ok(Value::Number(x / y)),
                    (TokenKind::Plus, Value::String(x), Value::String(y)) => Ok(Value::String(x + &y)),
                    (TokenKind::EqualEqual, x, y) => Ok(Value::Bool(x == y)),
                    (TokenKind::BangEqual, x, y) => Ok(Value::Bool(x != y)),
                    (TokenKind::Greater, Value::Number(x), Value::Number(y)) => Ok(Value::Bool(x > y)),
                    (TokenKind::GreaterEqual, Value::Number(x), Value::Number(y)) => Ok(Value::Bool(x >= y)),
                    (TokenKind::Less, Value::Number(x), Value::Number(y)) => Ok(Value::Bool(x < y)),
                    (TokenKind::LessEqual, Value::Number(x), Value::Number(y)) => Ok(Value::Bool(x <= y)),
                    _ => Err("operator does not support these value types".to_string()),
                }
            }
        }
    }
}
fn describe(expression: &Expr) -> String {
    match expression {
        Expr::Variable(name) => name.clone(),
        Expr::String(value) => format!("\"{}\"", value),
        Expr::Number(value) => value.to_string(),
        Expr::Bool(value) => value.to_string(),
        Expr::Call(name, _) => format!("{}(...)", name),
        Expr::Binary(_, _, _) => "event condition".to_string(),
    }
}
fn usage() {
    println!("XENOVA 0.1.0 — language prototype");
    println!("Usage:");
    println!("  xenova run <file.xeno>    Run a XENOVA source file");
    println!("  xenova check <file.xeno>  Check syntax without running");
    println!("  xenova --version          Show version");
}
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 && (args[1] == "--version" || args[1] == "-V") {
        println!("xenova {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.len() != 3 || (args[1] != "run" && args[1] != "check") {
        usage();
        process::exit(2);
    }
    let source = match fs::read_to_string(&args[2]) {
        Ok(source) => source,
        Err(error) => { eprintln!("Could not read '{}': {}", args[2], error); process::exit(1); }
    };
    let tokens = match Lexer::new(&source).scan() {
        Ok(tokens) => tokens,
        Err(error) => { eprintln!("Lexer error: {}", error); process::exit(1); }
    };
    let statements = match Parser::new(tokens).parse() {
        Ok(statements) => statements,
        Err(error) => { eprintln!("Parser error: {}", error); process::exit(1); }
    };
    if args[1] == "check" {
        println!("XENOVA: syntax OK — {} top-level statement(s).", statements.len());
        return;
    }
    let mut runtime = Runtime::new();
    if let Err(error) = runtime.run(&statements) {
        eprintln!("Runtime error: {}", error);
        process::exit(1);
    }
    for line in runtime.output { println!("{}", line); }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn parse_source(source: &str) -> Vec<Stmt> {
        let tokens = Lexer::new(source).scan().expect("lexer should succeed");
        Parser::new(tokens).parse().expect("parser should succeed")
    }
    #[test]
    fn prints_a_string() {
        let program = parse_source("print(\"Hello, XENOVA!\")");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("program should run");
        assert_eq!(runtime.output, vec!["Hello, XENOVA!"]);
    }
    #[test]
    fn evaluates_variables_and_math() {
        let program = parse_source("var score = 8\nscore = score + 2\nprint(score)");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("program should run");
        assert_eq!(runtime.output, vec!["10"]);
    }
    #[test]
    fn constants_cannot_be_reassigned() {
        let program = parse_source("const Language = \"XENOVA\"\nLanguage = \"Other\"");
        let mut runtime = Runtime::new();
        assert_eq!(runtime.run(&program).unwrap_err(), "cannot assign to constant 'Language'");
    }
    #[test]
    fn defines_and_calls_a_function() {
        let program = parse_source("function SayHello()\n print(\"Hello from a function!\")\nend\nSayHello()");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("function should run");
        assert_eq!(runtime.output, vec!["Hello from a function!"]);
    }
    #[test]
    fn passes_arguments_into_function_parameters() {
        let program = parse_source("function Greet(name)\n print(name)\nend\nGreet(\"Alex\")");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("function should run");
        assert_eq!(runtime.output, vec!["Alex"]);
        assert!(!runtime.variables.contains_key("name"), "parameter should not leak into global scope");
    }
    #[test]
    fn rejects_wrong_function_argument_count() {
        let program = parse_source("function Add(a, b)\n print(a + b)\nend\nAdd(1)");
        let mut runtime = Runtime::new();
        assert!(runtime.run(&program).unwrap_err().contains("expects 2 argument(s), received 1"));
    }
    #[test]
    fn rejects_unknown_function_calls() {
        let program = parse_source("Missing()");
        let mut runtime = Runtime::new();
        assert_eq!(runtime.run(&program).unwrap_err(), "undefined function 'Missing'");
    }
    #[test]
    fn return_exits_function_and_stops_later_statements() {
        let program = parse_source("function Test()\n return(42)\n print(\"unreachable\")\nend\nTest()");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("function should return");
        assert!(runtime.output.is_empty());
    }
    #[test]
    fn return_inside_if_exits_function() {
        let program = parse_source("function Test()\n if (true)\n return(7)\n end\n print(\"unreachable\")\nend\nTest()");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("nested return should work");
        assert!(runtime.output.is_empty());
    }
    #[test]
    fn rejects_return_at_top_level() {
        let program = parse_source("return(5)");
        let mut runtime = Runtime::new();
        assert_eq!(runtime.run(&program).unwrap_err(), "'return' can only be used inside a function");
    }
    #[test]
    fn while_repeats_until_condition_is_false() {
        let program = parse_source("var count = 0\nwhile (count < 3)\n print(count)\n count = count + 1\nend");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("loop should run");
        assert_eq!(runtime.output, vec!["0", "1", "2"]);
    }
    #[test]
    fn return_inside_while_exits_function() {
        let program = parse_source("function Find()\n var count = 0\n while (count < 5)\n if (count == 2)\n return(count)\n end\n count = count + 1\n end\n print(\"unreachable\")\nend\nFind()");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("return should exit loop and function");
        assert!(runtime.output.is_empty());
    }
    #[test]
    fn rejects_non_boolean_while_condition() {
        let program = parse_source("while (5)\n print(\"bad\")\nend");
        let mut runtime = Runtime::new();
        assert_eq!(runtime.run(&program).unwrap_err(), "while condition must evaluate to true or false");
    }
    #[test]
    fn for_range_iterates_from_start_to_exclusive_end() {
        let program = parse_source("for number in Range(1, 4)\n print(number)\nend");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("for loop should run");
        assert_eq!(runtime.output, vec!["1", "2", "3"]);
        assert!(!runtime.variables.contains_key("number"), "loop variable should not leak");
    }
    #[test]
    fn for_range_with_equal_or_descending_bounds_runs_zero_times() {
        let program = parse_source("for number in Range(3, 3)\n print(number)\nend\nfor other in Range(5, 2)\n print(other)\nend");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("empty ranges should run");
        assert!(runtime.output.is_empty());
    }
    #[test]
    fn for_loop_restores_previous_loop_variable() {
        let program = parse_source("var number = 99\nfor number in Range(1, 3)\n print(number)\nend\nprint(number)");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("loop should run");
        assert_eq!(runtime.output, vec!["1", "2", "99"]);
    }
    #[test]
    fn rejects_non_numeric_for_range_bounds() {
        let program = parse_source("for number in Range(1, true)\n print(number)\nend");
        let mut runtime = Runtime::new();
        assert_eq!(runtime.run(&program).unwrap_err(), "Range bounds must be numbers");
    }
    #[test]
    fn rejects_excessively_large_for_ranges() {
        let program = parse_source("for number in Range(0, 1000001)\n print(number)\nend");
        let mut runtime = Runtime::new();
        assert_eq!(runtime.run(&program).unwrap_err(), "Range cannot contain more than 1,000,000 iterations");
    }
    #[test]
    fn function_return_value_can_be_assigned_and_printed() {
        let program = parse_source("function Add(a, b)\\n return(a + b)\\nend\\nvar total = Add(4, 5)\\nprint(total)");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("function result should be assignable");
        assert_eq!(runtime.output, vec!["9"]);
    }
    #[test]
    fn function_return_value_can_be_used_in_an_expression() {
        let program = parse_source("function Double(value)\\n return(value * 2)\\nend\\nprint(Double(6) + 1)");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("function result should work in expressions");
        assert_eq!(runtime.output, vec!["13"]);
    }
    #[test]
    fn nested_function_calls_return_values() {
        let program = parse_source("function AddOne(value)\\n return(value + 1)\\nend\\nfunction Double(value)\\n return(value * 2)\\nend\\nprint(Double(AddOne(2)))");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("nested calls should work");
        assert_eq!(runtime.output, vec!["6"]);
    }
    #[test]
    fn function_without_return_produces_none() {
        let program = parse_source("function DoNothing()\\n print(\"ran\")\\nend\\nvar result = DoNothing()\\nprint(result)");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("void-like function should work");
        assert_eq!(runtime.output, vec!["ran", "none"]);
    }
    #[test]
    fn parses_event_declarations() {
        let program = parse_source("when (anyplayer) : joins\n    print(\"Welcome!\")\nend");
        assert!(matches!(program.first(), Some(Stmt::When(_, event, _)) if event == "joins"));
    }
    #[test]
    fn evaluates_if_else() {
        let program = parse_source("var score = 12\nif (score >= 10)\n print(\"Pass\")\nelse\n print(\"Try again\")\nend");
        let mut runtime = Runtime::new();
        runtime.run(&program).expect("program should run");
        assert_eq!(runtime.output, vec!["Pass"]);
    }
}
