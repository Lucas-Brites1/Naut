use crate::{interpreter::Interpreter, interpreter::Value, lexer::Lexer, parser::Parser};

pub struct Naut;

impl Naut {
    pub fn new() -> Self {
        Self {}
    }

    pub fn run_file(&mut self, filename: &str) -> Result<(), String> {
        let source = std::fs::read_to_string(filename)
            .map_err(|e| format!("Failed to read file '{}': {}", filename, e))?;

        self.run(&source, false)
    }

    fn run(&mut self, bootstraped_code: &str, debug: bool) -> Result<(), String> {
        let mut lexer = Lexer::new(&bootstraped_code);
        let tokens = lexer.tokenize();
        if debug {
            for t in &tokens {
                println!("Token: {}", t);
            }
        };

        let mut parser = Parser::new(&tokens, &bootstraped_code);
        let ast = parser.parse().map_err(|e| e.to_string())?;
        if parser.has_errors() {
            for err in parser.get_errors() {
                println!("{}", err);
            }
            return Err("Compilation failed due to erros".to_string());
        }

        let mut interpreter = Interpreter::new();
        return interpreter.interpret(ast);
    }
}
