use std::{fs,path::{Path,PathBuf},process::{Command,Output},time::{SystemTime,UNIX_EPOCH}};

// Native expected outputs remain authoritative.
const POSITIVE:&[(&str,&str)]=&[
    ("isobject","True\nFalse\nTrue\nFalse\nTrue\nFalse\nFalse\nFalse\nFalse\n"),
    ("type-value-copy","FIRST=Changed:99\nSECOND=Alice:40\n"),
    ("type-nested-value-copy","NAME=Fredrik\nCITY=Linkoping\nCODE=A\nVALUE=10\n"),
    ("type-array-members","FIRST=99:changed\nSECOND=10:one\nBOUNDS=1:3\n"),
    ("type-array-option-base","LOW=1\nHIGH=3\nFIRST=10\nLAST=30\n"),
    ("module-nested-type-value-copy","Original\nStockholm\n11122\n10\n20\nStockholm\n"),
    ("module-type-values","BUILD=XPScript:42\n"),
];
const NEGATIVE:&[(&str,&str)]=&[("type-cycle-error","cyclic Type definition"),("type-array-nonconstant-bound-error","not a constant")];
fn fixture(name:&str)->PathBuf{
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reference-types").join(format!("{name}.xps"))
}
fn stdout(out:&Output)->String{
    String::from_utf8(out.stdout.clone()).unwrap().replace("\r\n","\n")
}
fn stderr(out:&Output)->String{String::from_utf8_lossy(&out.stderr).into_owned()}
fn native(path:&Path,debug:bool)->Output{
    let mut cmd=Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
    cmd.arg("run").arg(path);
    if debug{cmd.arg("--debug");}
    cmd.output().unwrap()
}

#[test]
fn reference_types_native(){
    for &(name,expected) in POSITIVE{
        for debug in [false,true]{
            let out=native(&fixture(name),debug);
            assert!(out.status.success(),"{name}: {}",stderr(&out));
            assert_eq!(stdout(&out),expected,"{name}, debug={debug}");
        }
    }
}

struct Temp(PathBuf);
impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}

// Use a prebuilt reference compiler. All input copies and output artifacts
// live in an isolated temporary directory, never in the reference repository.
#[test]
#[ignore = "requires the pinned XPscript AST compiler and .NET 10"]
fn differential_reference_types(){
    let dll=fs::canonicalize(std::env::var_os("XPSCRIPT_REFERENCE_COMPILER")
        .expect("set XPSCRIPT_REFERENCE_COMPILER to the pinned xpscriptc.dll")).unwrap();
    let dir=Temp(std::env::temp_dir().join(format!("xps-type-diff-{}-{}",std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos())));
    fs::create_dir(&dir.0).unwrap();
    let mut differences=Vec::new();
    for &(name,expected) in POSITIVE{
        let case=dir.0.join(name);
        fs::create_dir(&case).unwrap();
        let source=case.join(format!("{name}.xps"));
        fs::copy(fixture(name),&source).unwrap();
        let output_dir=case.join("reference");
        let executable=output_dir.join("Generated.dll");
        let compiled=Command::new("dotnet").arg(&dll).arg("ast-compile").arg(&source).arg("-o")
            .arg(&output_dir).current_dir(&case).output().unwrap();
        let reference_output=if compiled.status.code()==Some(0)&&executable.is_file(){
            let reference=Command::new("dotnet").arg(&executable).current_dir(&case).output().unwrap();
            println!("{name}: AST run exit {:?}, stdout {:?}, stderr {:?}",reference.status.code(),stdout(&reference),stderr(&reference));
            let ast_expected=if name=="isobject"{
                "True\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\n"
            }else{expected};
            if reference.status.code()!=Some(0)||stdout(&reference)!=ast_expected{
                differences.push(format!("{name}: AST expected stdout {ast_expected:?}, got exit {:?}, stdout {:?}, stderr {:?}",reference.status.code(),stdout(&reference),stderr(&reference)));
            }
            Some(reference)
        }else{
            differences.push(format!("{name}: AST compile failed {:?}: {} {}",compiled.status.code(),stdout(&compiled),stderr(&compiled)));
            None
        };
        for debug in [false,true]{
            let actual=native(&source,debug);
            println!("{name}, debug={debug}: reference compile exit {:?}, reference run exit {:?}, native exit {:?}",
                compiled.status.code(),reference_output.as_ref().and_then(|out|out.status.code()),actual.status.code());
            if actual.status.code()!=Some(0)||stdout(&actual)!=expected{
                differences.push(format!("{name}, debug={debug}: expected native stdout {expected:?}, got exit {:?}, stdout {:?}, stderr {:?}",actual.status.code(),stdout(&actual),stderr(&actual)));
            }
        }
    }
    for &(name,diagnostic) in NEGATIVE{
        let case=dir.0.join(name);
        fs::create_dir(&case).unwrap();
        let source=case.join(format!("{name}.xps"));
        fs::copy(fixture(name),&source).unwrap();
        let output_dir=case.join("reference");
        let executable=output_dir.join("Generated.dll");
        let reference=Command::new("dotnet").arg(&dll).arg("ast-compile").arg(&source).arg("-o")
            .arg(&output_dir).current_dir(&case).output().unwrap();
        println!("{name}: reference compile exit {:?}: {} {}",reference.status.code(),stdout(&reference),stderr(&reference));
        // Never execute the recursive fixture, even when AST emits a DLL.
        let matches_ast=match name{
            "type-cycle-error"=>reference.status.code()==Some(0)&&executable.is_file(),
            "type-array-nonconstant-bound-error"=>reference.status.code()==Some(2)&&!executable.exists()
                &&stderr(&reference).contains("XPS1012: Fixed Type array bounds must be integer constants."),
            _=>panic!("Missing AST expectation for {name}"),
        };
        if !matches_ast{
            differences.push(format!("{name}: unexpected AST compile outcome: {:?}: {} {}",reference.status.code(),stdout(&reference),stderr(&reference)));
        }
        for debug in [false,true]{
            let mut cmd=Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
            cmd.arg("validate").arg(&source);
            if debug{cmd.arg("--debug");}
            let actual=cmd.output().unwrap();
            if !actual.status.code().is_some_and(|code|code!=0)||
                !(stderr(&actual).contains(diagnostic)||stdout(&actual).contains(diagnostic)){
                differences.push(format!("{name}, debug={debug}: expected native rejection containing {diagnostic:?}, got {:?}: {} {}",actual.status.code(),stdout(&actual),stderr(&actual)));
            }
        }
    }
    assert!(differences.is_empty(),"{}",differences.join("\n"));
}
