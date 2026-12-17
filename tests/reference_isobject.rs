use std::{fs,path::{Path,PathBuf},process::{Command,Output},time::{SystemTime,UNIX_EPOCH}};

const POSITIVE:&[(&str,&str)]=&[("isobject","True\nFalse\nTrue\nFalse\nTrue\nFalse\nFalse\nFalse\nFalse\n")];
const NEGATIVE:&[(&str,&str,&str)]=&[];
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
fn isobject_native(){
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
#[ignore = "requires a prebuilt pinned XPscript compiler and .NET 10"]
fn differential_reference_isobject(){
    let dll=fs::canonicalize(std::env::var_os("XPSCRIPT_REFERENCE_COMPILER")
        .expect("set XPSCRIPT_REFERENCE_COMPILER to the pinned xpscriptc.dll")).unwrap();
    let dir=Temp(std::env::temp_dir().join(format!("xps-isobject-diff-{}-{}",std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos())));
    fs::create_dir(&dir.0).unwrap();
    let mut differences=Vec::new();
    for (name,positive) in POSITIVE.iter().map(|(n,_)|(*n,true))
        .chain(NEGATIVE.iter().map(|(n,_,_)|(*n,false))){
        let case=dir.0.join(name);
        fs::create_dir(&case).unwrap();
        let source=case.join(format!("{name}.xps"));
        fs::copy(fixture(name),&source).unwrap();
        let executable=case.join(if cfg!(windows){"reference.exe"}else{"reference"});
        let compiled=Command::new("dotnet").arg(&dll).arg(&source).arg("-o")
            .arg(&executable).arg("--runtime=false").current_dir(&case).output().unwrap();
        if !compiled.status.success(){
            differences.push(format!("{name}: reference compile failed ({:?}): {}\n{}",compiled.status.code(),stdout(&compiled),stderr(&compiled)));
            continue;
        }
        let reference=Command::new(&executable).current_dir(&case).output().unwrap();
        for debug in [false,true]{
            let actual=native(&source,debug);
            println!("{name}, debug={debug}: reference exit {:?}, native exit {:?}",
                reference.status.code(),actual.status.code());
            if !positive{
                println!("reference diagnostic: {}\nnative diagnostic: {}",stderr(&reference),stderr(&actual));
            }
            if reference.status.success()!=positive||actual.status.success()!=positive||
                reference.status.code()!=actual.status.code()||stdout(&reference)!=stdout(&actual){
                differences.push(format!("{name}, debug={debug}: reference exit {:?}, stdout {:?}, stderr {:?}; native exit {:?}, stdout {:?}, stderr {:?}",
                    reference.status.code(),stdout(&reference),stderr(&reference),
                    actual.status.code(),stdout(&actual),stderr(&actual)));
            }
        }
    }
    assert!(differences.is_empty(),"{}",differences.join("\n"));
}
