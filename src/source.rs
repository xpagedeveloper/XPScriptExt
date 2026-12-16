//! Expand source-only Include directives and retain file-local line locations.
use crate::{charset::{decode_text_input,Charset},lexer::{self,Kind,Token}};
use std::{collections::HashSet,fs,path::{Path,PathBuf}};

pub(crate) struct SourceFile {
    pub path:PathBuf,
    pub first:usize,
    pub lines:usize,
}
#[cfg(unix)]
type Identity=(u64,u64);
#[cfg(not(unix))]
type Identity=PathBuf;
fn identity(path:&Path,metadata:&fs::Metadata)->Identity {
    #[cfg(unix)] {use std::os::unix::fs::MetadataExt;let _=path;(metadata.dev(),metadata.ino())}
    #[cfg(not(unix))] {let _=metadata;path.to_path_buf()}
}
#[derive(Default)]
struct Loader {
    files:Vec<SourceFile>,
    seen:HashSet<Identity>,
    stack:Vec<(Identity,PathBuf)>,
    tokens:Vec<Token>,
    next_line:usize,
}
impl Loader {
    fn expand(&mut self,path:&Path)->Result<(),String> {
        let path=fs::canonicalize(path).map_err(|e|crate::debug::diagnostic(format!("{}: {e}",path.display())))?;
        crate::debug::trace(format_args!("source {}",path.display()));
        let meta=fs::metadata(&path).map_err(|e|crate::debug::diagnostic(format!("{}: {e}",path.display())))?;
        if !meta.is_file(){return Err(crate::debug::diagnostic(format!("{}: source must be a regular file",path.display())));}
        let key=identity(&path,&meta);
        if let Some(i)=self.stack.iter().position(|(id,_)|id==&key){
            let mut chain:Vec<_>=self.stack[i..].iter().map(|(_,p)|p.display().to_string()).collect();
            chain.push(path.display().to_string());
            return Err(crate::debug::diagnostic(format!("Include cycle detected: {}",chain.join(" -> "))));
        }
        if self.seen.contains(&key){return Ok(());}
        if self.stack.len()>=128{return Err(crate::debug::diagnostic("Include nesting exceeds 128 files"));}
        self.seen.insert(key.clone());
        self.stack.push((key,path.clone()));
        let bytes=fs::read(&path).map_err(|e|crate::debug::diagnostic(format!("{}: {e}",path.display())))?;
        let text=decode_text_input(&bytes,Charset::Utf8).map_err(|e|crate::debug::diagnostic(format!("{}: {e}",path.display())))?;
        // Normalize lone CR as well as CRLF, so physical source lines remain consistent.
        let text=text.replace("\r\n","\n").replace('\r',"\n");
        let mut tokens=lexer::lex_text(&text).map_err(|e|format!("{}: {e}",path.display()))?;
        let eof=tokens.pop().expect("lexer always emits EOF");
        let first=self.next_line;
        self.next_line=self.next_line.checked_add(eof.line).ok_or_else(||crate::debug::diagnostic("source line overflow"))?;
        self.files.push(SourceFile{path:path.clone(),first,lines:eof.line});
        // Each physical file gets disjoint line IDs before recursion; the order of tokens
        // is the textual expansion order, not the numerical order of those IDs.
        let mut begin=0;
        while begin<tokens.len(){
            let end=tokens[begin..].iter().position(|t|t.kind==Kind::Newline)
                .map_or(tokens.len(),|i|begin+i);
            let line=&tokens[begin..end];
            if matches!(line.first().map(|t|&t.kind),Some(Kind::Word(s)) if s=="include"){
                let site=format!("{}({})",path.display(),line[0].line);
                let [_,Token{kind:Kind::Text(name),..}]=line else {
                    return Err(crate::debug::diagnostic(format!("{site}: expected Include \"file.xps\"")));
                };
                if name.is_empty(){return Err(crate::debug::diagnostic(format!("{site}: Include requires a source path")));}
                let target=Path::new(name);
                if !target.extension().and_then(|e|e.to_str()).is_some_and(|e|e.eq_ignore_ascii_case("xps")){
                    return Err(crate::debug::diagnostic(format!("{site}: Include requires a .xps source file")));
                }
                // Do not reinterpret a foreign Windows drive/UNC path as a Unix filename.
                #[cfg(not(windows))]
                if name.as_bytes().get(1)==Some(&b':')||name.starts_with('\\'){
                    return Err(crate::debug::diagnostic(format!("{site}: Windows path is not a native absolute path")));
                }
                #[cfg(windows)]
                if target.has_root()&&!target.is_absolute() ||
                    matches!(target.components().next(),Some(std::path::Component::Prefix(_)))&&!target.is_absolute(){
                    return Err(crate::debug::diagnostic(format!("{site}: Include requires a relative or fully qualified absolute path")));
                }
                let target=if target.is_absolute(){target.to_path_buf()}else{path.parent().ok_or_else(||crate::debug::diagnostic("source has no parent directory"))?.join(target)};
                self.expand(&target).map_err(|e|format!("{site}: {e}"))?;
            }else{
                self.tokens.extend(line.iter().cloned().map(|mut t|{t.line+=first-1;t}));
            }
            // Keep a statement boundary even when an included file lacks a final newline.
            let physical=tokens.get(end).map_or(eof.line,|t|t.line);
            self.tokens.push(Token{kind:Kind::Newline,line:first+physical-1,spelling:None});
            begin=end.saturating_add(1);
        }
        self.stack.pop();
        Ok(())
    }
}
pub(crate) fn load(path:&Path)->Result<(Vec<Token>,Vec<SourceFile>),String>{
    let mut loader=Loader{next_line:1,..Loader::default()};
    loader.expand(path)?;
    let root=&loader.files[0];
    loader.tokens.push(Token{kind:Kind::Eof,line:root.first+root.lines-1,spelling:None});
    Ok((loader.tokens,loader.files))
}
pub(crate) fn remap_error(error:String,files:&[SourceFile])->String{
    // Existing parser/codegen diagnostics carry a leading "line N:" location.
    if let Some((number,message))=error.strip_prefix("line ").and_then(|s|s.split_once(':')){
        if let Ok(id)=number.parse::<usize>(){
            if let Some(file)=files.iter().find(|f|id>=f.first&&id-f.first<f.lines){
                return format!("{}({}):{}",file.path.display(),id-file.first+1,message);
            }
        }
    }
    error
}
