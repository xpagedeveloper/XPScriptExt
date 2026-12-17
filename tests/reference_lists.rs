use std::{fs,path::{Path,PathBuf},process::{Command,Output},time::{SystemTime,UNIX_EPOCH}};

const POSITIVE:&[(&str,&str)]=&[
    ("null-array-list-runtime","ARRAY_EMPTY=True\nARRAY_NULL=True\nARRAY_NULL_TYPE=NULL\nARRAY_MUTATE_TO_NULL=True\nARRAY_MUTATE_TO_EMPTY=True\nREDIM_EMPTY=True\nREDIM_NULL=True\nREDIM_NEW_EMPTY=True\nLIST_EMPTY=True\nLIST_NULL=True\nLIST_NULL_TYPE=NULL\nLIST_MUTATE_TO_NULL=True\nLIST_MUTATE_TO_EMPTY=True\nNULL_ARRAY_LIST_RUNTIME=OK\n"),
    ("lists-classes-list-only","ADMIN=Fredrik\nadmin:Fredrik\nguest:Guest\nGUEST-ERASED\n"),
    ("forall-iterable-array-list-only","FORALL_ARRAY_LIST=OK\n"),
    ("list-mutation-and-parameters","a=one\nc=three\nchanged\nc\nd\na\nshared\nFalse\n"),
];
const NEGATIVE:&[(&str,&str,&str)]=&[
    ("forall-multidim-error","","XPScript error 13 at"),
    ("list-missing-key","before\n","XPScript error 9 at"),
];
fn fixture(name:&str)->PathBuf{
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reference-lists").join(format!("{name}.xps"))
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
fn pinned_list_reference_fixtures(){
    for &(name,expected) in POSITIVE{
        for debug in [false,true]{
            let out=native(&fixture(name),debug);
            assert!(out.status.success(),"{name}: {}",stderr(&out));
            assert_eq!(stdout(&out),expected,"{name}, debug={debug}");
        }
    }
}

#[test]
fn reference_list_error_fixtures(){
    for &(name,expected,error) in NEGATIVE{
        let path=fixture(name);
        xpscriptext::compile_file(&path).unwrap();
        for debug in [false,true]{
            let out=native(&path,debug);
            assert_eq!(out.status.code(),Some(1),"{name}: {}",stderr(&out));
            assert_eq!(stdout(&out),expected,"{name}");
            assert!(stderr(&out).contains(error),"{name}: {}",stderr(&out));
        }
    }
}

struct Temp(PathBuf);
impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}

// Use a prebuilt reference compiler. All input copies and output artifacts
// live in an isolated temporary directory, never in the reference repository.
#[test]
#[ignore = "requires the pinned XPscript AST compiler and .NET 10"]
fn differential_reference_lists(){
    let dll=fs::canonicalize(std::env::var_os("XPSCRIPT_REFERENCE_COMPILER")
        .expect("set XPSCRIPT_REFERENCE_COMPILER to the pinned xpscriptc.dll")).unwrap();
    let dir=Temp(std::env::temp_dir().join(format!("xps-list-diff-{}-{}",std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos())));
    fs::create_dir(&dir.0).unwrap();
    let mut differences=Vec::new();
    for (name,expected,error) in POSITIVE.iter().map(|&(n,s)|(n,s,None))
        .chain(NEGATIVE.iter().map(|&(n,s,e)|(n,s,Some(e)))){
        let case=dir.0.join(name);
        fs::create_dir(&case).unwrap();
        let source=case.join(format!("{name}.xps"));
        fs::copy(fixture(name),&source).unwrap();
        let output_dir=case.join("reference");
        let executable=output_dir.join("Generated.dll");
        let compiled=Command::new("dotnet").arg(&dll).arg("ast-compile").arg(&source).arg("-o")
            .arg(&output_dir).current_dir(&case).output().unwrap();
        if !compiled.status.success()||!executable.is_file(){
            differences.push(format!("{name}: reference compile failed ({:?}): {}\n{}",compiled.status.code(),stdout(&compiled),stderr(&compiled)));
            continue;
        }
        let reference=Command::new("dotnet").arg(&executable).current_dir(&case).output().unwrap();
        for debug in [false,true]{
            let actual=native(&source,debug);
            println!("{name}, debug={debug}: reference exit {:?}, native exit {:?}",
                reference.status.code(),actual.status.code());
            if error.is_some(){
                println!("reference diagnostic: {}\nnative diagnostic: {}",stderr(&reference),stderr(&actual));
            }
            let native_code=if error.is_some(){1}else{0};
            let (ast_code,ast_stdout)=match name{
                "null-array-list-runtime"=>(0,"ARRAY_EMPTY=True\nARRAY_NULL=False\nARRAY_NULL_TYPE=NULL\nARRAY_MUTATE_TO_NULL=False\nARRAY_MUTATE_TO_EMPTY=True\nREDIM_EMPTY=True\nREDIM_NULL=False\nREDIM_NEW_EMPTY=True\nLIST_EMPTY=True\nLIST_NULL=False\nLIST_NULL_TYPE=NULL\nLIST_MUTATE_TO_NULL=False\nLIST_MUTATE_TO_EMPTY=True\nNULL_ARRAY_LIST_RUNTIME=OK\n"),
                "forall-multidim-error"=>(0,"System.Object[]\nSystem.Object[]\n"),
                _=>(native_code,expected),
            };
            if reference.status.code()!=Some(ast_code)||stdout(&reference)!=ast_stdout||
                (name=="list-missing-key"&&!stderr(&reference).contains("List element does not exist: absent"))||
                actual.status.code()!=Some(native_code)||stdout(&actual)!=expected||
                error.is_some_and(|message|!stderr(&actual).contains(message)){
                differences.push(format!("{name}, debug={debug}: reference exit {:?}, stdout {:?}, stderr {:?}; native exit {:?}, stdout {:?}, stderr {:?}",
                    reference.status.code(),stdout(&reference),stderr(&reference),
                    actual.status.code(),stdout(&actual),stderr(&actual)));
            }
        }
    }
    assert!(differences.is_empty(),"{}",differences.join("\n"));
}
