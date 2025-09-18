mod interpreter;
mod lexer;
mod naut;
mod parser;

use naut::Naut;

fn main() {
    match Naut::new().run_file("Naut/examples/001.naut") {
        Ok(()) => println!("Execution completed successfully!"),
        Err(e) => eprintln!("Error: {}", e),
    }
}
