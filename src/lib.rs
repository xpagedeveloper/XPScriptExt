pub mod ast;
pub mod lexer;
pub mod parser;
pub mod codegen;
pub fn compile(source: &str) -> Result<String, String> {
    codegen::generate(&parser::parse(lexer::lex(source)?)?)
}

pub mod builtins;

pub mod charset;
