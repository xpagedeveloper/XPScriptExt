use std::process::Command;

#[test]
fn shared_identity_and_nothing(){
    for debug in [false,true]{
        for (file,expected,code) in [("class-instances","42\n42\n0\n",0),("class-nothing","",1),
            ("class-flow","42\n91\n42\n91\n42\n",0),("class-flow-reset","",1)]{
            let mut cmd=Command::new(env!("CARGO_BIN_EXE_xpscriptext"));
            cmd.arg("run").arg(format!("tests/fixtures/{file}.xps"));
            if debug{cmd.arg("--debug");}
            let out=cmd.output().unwrap();
            let err=String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(),Some(code),"{err}");
            assert_eq!(String::from_utf8(out.stdout).unwrap().replace("\r\n","\n"),expected);
            if code==1{assert!(err.contains("XPScript error 91")&&err.contains("Object variable not set"),"{err}");}
        }
    }
}

#[test]
fn reject_invalid_set_and_private_access(){
    for (statement,expected) in [
        ("GoTo done\nDim a As A\ndone:","duplicate variable"),
        ("On Error Resume Next\nIf True Then\nDim inner As A\nEnd If","declare Class locals at procedure scope"),
        ("Set a = New B","incompatible Class"),
        ("Set a = b","incompatible Class"),
        ("Print a.secret","private Class field"),
        ("a.secret = 1","private Class field"),
        ("Print a.missing","unknown Class field"),
        ("Dim a As Long","duplicate variable"),
        ("Set a = New A\nSet b = New B","reference fields"),
    ]{
        let source=format!("Class A\nPrivate secret As Long\nEnd Class\nClass B\nPublic child As A\nEnd Class\nSub Main()\nDim a As A\nDim b As B\n{statement}\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected),"{err}");
    }
}
