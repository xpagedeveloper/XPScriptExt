pub mod ast;
pub mod lexer;
pub mod parser;
pub mod codegen;
pub fn compile(source: &str) -> Result<String, String> {
    codegen::generate(&parser::parse(lexer::lex(source)?)?)
}

pub mod builtins;

pub mod charset;

pub fn compile_bytes(source: &[u8]) -> Result<String, String> {
    let source=charset::decode_text_input(source,charset::Charset::Utf8)?;
    codegen::generate(&parser::parse(lexer::lex_text(&source)?)?)
}

mod source;

/// Compile a source file and its includes using file-local source locations.
pub fn compile_file(path: &std::path::Path) -> Result<String, String> {
    let (tokens,files)=source::load(path)?;
    let program=parser::parse(tokens).map_err(|e|source::remap_error(e,&files))?;
    codegen::generate_with_sources(&program,&files).map_err(|e|source::remap_error(e,&files))
}
