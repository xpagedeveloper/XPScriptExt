use std::{collections::BTreeSet,fs,path::{Path,PathBuf},process::Command,time::{SystemTime,UNIX_EPOCH}};
use xpscriptext::builtins::{BUILTINS,documentation_path,json};
fn root()->&'static Path{Path::new(env!("CARGO_MANIFEST_DIR"))}
fn sample<'a>(page:&'a str,language:&str)->&'a str{
    let marker=format!("\n```{language}\n");
    page.split_once(&marker).unwrap().1.split_once("\n```").unwrap().0
}
fn example(page:&str)->&str{sample(page,"xps")}
fn expected(page:&str)->&str{sample(page.split_once("Expected output:").unwrap().1,"text")}
#[test]
fn api_inventory_and_reference_are_synchronized(){
    let snapshot=fs::read_to_string(root().join("docs/api.json")).unwrap();
    assert_eq!(snapshot.trim(),json(""),"Regenerate docs/api.json from symbols --result-format json");
    let index=fs::read_to_string(root().join("docs/functions/README.md")).unwrap();
    let mut pages=BTreeSet::from(["README.md".to_string()]);
    for b in BUILTINS {
        let path=documentation_path(b.name);
        let full=root().join(&path);
        let name=full.file_name().unwrap().to_str().unwrap();
        assert!(pages.insert(name.to_string()),"duplicate path: {path}");
        let page=fs::read_to_string(&full).unwrap().replace("\r\n","\n");
        assert!(page.starts_with(&format!("# {}\n",b.name)));
        assert!(page.contains(b.description),"stale description: {}",b.name);
        let syntax=if b.returns=="Void"{format!("{} {}",b.name,b.parameters)}else{format!("{}({})",b.name,b.parameters)};
        assert_eq!(sample(&page,"text"),syntax,"{}",b.name);
        assert!(page.contains(&format!("Return type: `{}`",b.returns)));
        assert!(index.contains(&format!("[{}]({name})",b.name)));
        assert!(json(b.name).contains(&format!("\"documentation\":\"{path}\"")));
        xpscriptext::compile(example(&page)).unwrap_or_else(|e|panic!("{}: {e}",b.name));
    }
    let actual=fs::read_dir(root().join("docs/functions")).unwrap().map(|e|e.unwrap().file_name().into_string().unwrap()).collect::<BTreeSet<_>>();
    assert_eq!(actual,pages,"stale or missing function pages");
    for path in ["docs/source-includes.md","docs/text-encoding.md","docs/select-case.md","docs/arrays.md"] {
        assert!(root().join(path).is_file());
        assert!(snapshot.contains(&format!("\"documentation\":\"{path}\"")));
    }
}
struct Temp(PathBuf);
impl Drop for Temp {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
fn run(path:&Path)->String{
    let out=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(path).output().unwrap();
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().replace("\r\n","\n")
}
#[test]
fn documented_examples_execute_with_expected_output(){
    let dir=std::env::temp_dir().join(format!("xps-docs-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    let _cleanup=Temp(dir.clone());
    let path=dir.join("reference.xps");
    let mut program=String::new();
    let mut main=String::from("Sub Main()\n");
    let mut output=String::new();
    for (i,b) in BUILTINS.iter().enumerate(){
        let page=fs::read_to_string(root().join(documentation_path(b.name))).unwrap().replace("\r\n","\n");
        let code=example(&page);
        let want=format!("{}\n",expected(&page));
        if matches!(b.name,"Erl"|"ErrFile"|"ErrFunc"){
            fs::write(&path,code).unwrap();
            assert_eq!(run(&path),want,"{}",b.name);
        }else{
            // Run ordinary samples in separate procedures in one native compilation.
            let name=format!("DocSample{i}");
            program.push_str(&code.replacen("Sub Main()",&format!("Sub {name}()"),1));
            program.push('\n');
            main.push_str(&format!("Print \"{}\"\nCall {name}()\n",b.name));
            output.push_str(&format!("{}\n{want}",b.name));
        }
    }
    main.push_str("End Sub\n");
    program.push_str(&main);
    fs::write(&path,program).unwrap();
    assert_eq!(run(&path),output);
}
