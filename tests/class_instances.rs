Warning: truncated output (original token count: 9994)
Total output lines: 618

use std::process::Command;

#[test]
fn shared_identity_and_nothing(){
    for debug in [false,true]{
        for (file,expected,code) in [("class-inspection","True\nOBJECT\n9\nTrue\nCOUNTER\n34\nTrue\nOBJECT\n9\n",0),
            ("class-reference-graph","42\n42\n",0),
            ("class-reference-declarations","True\nOBJECT\nTrue\nOBJECT\n",0),
            ("class-inspection-storage","True\nOBJECT\n9\nCOUNTER\n34\nOBJECT\n9\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\nFalse\n",0),
            ("class-instances","42\n42\n0\n",0),("class-nothing","",1),
            ("class-flow","42\n91\n42\n91\n42\n",0),("class-flow-reset","",1),
            ("class-storage","42\n",0),("class-persistent","41\n41\n0\n42\n42\n",0),
            ("class-nested-flow","42\n43\n0\n",0)]{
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
        ("Static a As A","duplicate variable"),
        ("On Error Resume Next\nIf True Then\nDim inner As A\nEnd If\nSet inner = New A","Set requires a Class variable"),
        ("Print CInt(a)","does not accept a Class reference"),
        ("Print IsObject(a, b)","expects"),
        ("Print TypeName(a.secret)","private Class field"),
        ("Set a = New B","incompatible Class"),
        ("Set a = b","incompatible Class"),
        ("Print a.secret","private Class field"),
        ("a.secret = 1","private Class field"),
        ("Print a.missing","unknown Class field"),
        ("Dim a As Long","duplicate variable"),
        ("Set b.child = New B","incompatible Class"),
    ]{
        let source=format!("Class A\nPrivate secret As Long\nEnd Class\nClass B\nPublic child As A\nEnd Class\nSub Main()\nDim a As A\nDim b As B\n{statement}\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected),"{err}");
    }
}

#[test]
fn allow_reference_graph_declarations_without_allocating_objects(){
    for declarations in [
        "Class Node\nPublic NextNode As Node\nEnd Class",
        "Class First\nPublic NextNode As Second\nEnd Class\nClass Second\nPublic NextNode As First\nEnd Class",
    ]{
        let class=if declarations.starts_with("Class Node"){"Node"}else{"First"};
        let source=format!("{declarations}\nSub Main()\nDim root As {class}\nSet root = Nothing\nPrint IsObject(root)\nEnd Sub\n");
        assert!(xpscriptext::compile(&source).is_ok(),"reference graph declaration must not allocate a cycle");
    }
}

#[test]
fn unsupported_class_methods_and_properties_have_explicit_diagnostics() {
    for (declaration, expected) in [
        ("Public Property Value As Long", "Class methods and properties are not supported yet"),
    ] {
        let source = format!("Class Counter\n{declaration}\nEnd Class\nSub Main()\nEnd Sub\n");
        let err = xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected), "{err}");
    }
}

#[test]
fn class_instance_method_mutates_shared_receiver() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_xpscriptext"))
        .args(["run", "tests/fixtures/class-method-basic.xps"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8(output.stdout).unwrap().replace("\r\n", "\n"), "2\n");
}

#[test]
fn class_method_declarations_reject_unsupported_signatures_and_duplicates() {
    for (members, expected) in [
        ("Public Sub Reset(ByVal value() As Long)\nEnd Sub", "Class methods currently support scalar parameters only"),
        ("Public Sub Reset(ByRef value As Counter)\nEnd Sub", "Class parameters are not supported yet"),
        ("Public Sub Reset()\nEnd Sub\nPublic Sub Reset()\nEnd Sub", "duplicate Class member"),
        ("Public Value As Long\nPublic Sub Value()\nEnd Sub", "duplicate Class member"),
    ] {
        let source = format!("Class Counter\n{members}\nEnd Class\nSub Main()\nEnd Sub\n");
        let err = xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected), "{err}");
    }
}

#[test]
fn class_method_private_field_and_nothing_receiver() {
    for (name,body,expected_code,expected_output) in [
        ("private-field", "Class Counter\nPrivate Value As Long\nPublic Sub Increment()\nValue = Value + 1\nEnd Sub\nEnd Class\nSub Main()\nDim counter As Counter\nSet counter = New Counter\ncounter.Increment()\nEnd Sub\n", 0, ""),
        ("nothing-receiver", "Class Counter\nPublic Sub Reset()\nEnd Sub\nEnd Class\nSub Main()\nDim counter As Counter\ncounter.Reset()\nEnd Sub\n", 1, ""),
    ] {
        let path=std::env::temp_dir().join(format!("xpscriptext-class-method-{name}-{}.xps",std::process::id()));
        std::fs::write(&path,body).unwrap();
        let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
        let _=std::fs::remove_file(&path);
        let stderr=String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(),Some(expected_code),"{name}: {stderr}");
        assert_eq!(String::from_utf8_lossy(&output.stdout),expected_output);
        if expected_code==1 {assert!(stderr.contains("Object variable not set"),"{stderr}");}
    }
}

#[test]
fn class_method_nested_control_flow() {
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext"))
        .args(["run","tests/fixtures/class-method-control-flow.xps"])
        .output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"3\n");
}

#[test]
fn class_method_chained_receiver_preserves_alias_identity() {
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext"))
        .args(["run","tests/fixtures/class-method-chained-receiver.xps"])
        .output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"2\n2\n");
}

#[test]
fn class_method_for_and_select_case() {
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext"))
        .args(["run","tests/fixtures/class-method-for-select.xps"])
        .output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"10\n");
}

#[test]
fn class_method_scalar_byval_arguments() {
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext"))
        .args(["run","tests/fixtures/class-method-byval.xps"])
        .output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"8\n5\n");
}

#[test]
fn class_method_scalar_byref_aliases_caller_slots() {
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext"))
        .args(["run","tests/fixtures/class-method-byref.xps"])
        .output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"7\n12\n");
}

#[test]
fn class_method_calls_private_sibling_with_byref() {
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext"))
        .args(["run","tests/fixtures/class-method-private-call.xps"])
        .output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"5\n5\n");
}

#[test]
fn class_method_reference_field_allocation_and_access() {
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext"))
        .args(["run","tests/fixtures/class-method-reference-fields.xps"])
        .output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"8\n12\n");
}

#[test]
fn class_method_local_object_reference_preserves_identity() {
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext"))
        .args(["run","tests/fixtures/class-method-local-object.xps"])
        .output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"21\n21\n");
}

#[test]
fn class_method_private_self_field_byref_aliases_storage() {
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext"))
        .args(["run","tests/fixtures/class-method-self-field-byref.xps"])
        .output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"5\n");
}

#[test]
fn class_function_private_sibling_returns_value() {
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext"))
        .args(["run","tests/fixtures/class-function-sibling-call.xps"])
        .output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"7\n");
}

#[test]
fn class_function_sibling_byval_argument_preserves_receiver_field() {
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext"))
        .args(["run","tests/fixtures/class-function-byval.xps"])
        .…4994 tokens truncated…ub\nEnd Class\nSub Main()\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains("cannot Override a Final Class method"),"{err}");
    }
}

#[test]
fn polymorphic_byval_preserves_concrete_graph_and_isolation(){
    let source="Class Node\nPublic Value As Long\nPublic LeftNode As Node\nPublic RightNode As Node\nPublic Virtual Sub Change()\nPrint 0\nEnd Sub\nPublic Sub CopyGraph(ByVal other As Node)\nPrint TypeName(other)\nCall other.Change()\nother.LeftNode.Value = 99\nPrint other.RightNode.Value\nother.LeftNode.LeftNode.Value = 88\nPrint other.Value\nEnd Sub\nEnd Class\nClass Leaf Extend Node\nPublic Extra As Long\nPublic Override Sub Change()\nPrint Extra\nExtra = 100\nEnd Sub\nEnd Class\nSub Main()\nDim root As Leaf\nDim child As Leaf\nDim aliasRoot As Node\nSet root = New Leaf\nSet child = New Leaf\nroot.Value = 7\nroot.Extra = 42\nchild.Value = 8\nSet root.LeftNode = child\nSet root.RightNode = child\nSet child.LeftNode = root\nSet aliasRoot = root\nCall root.CopyGraph(root)\nCall root.CopyGraph(aliasRoot)\nPrint root.Value\nPrint child.Value\nPrint root.Extra\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-polymorphic-byval-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"LEAF\n42\n99\n88\nLEAF\n42\n99\n88\n7\n8\n42\n");
}

#[test]
fn polymorphic_byval_rejects_downcasts_and_siblings(){
    for argument in ["baseItem","siblingItem"] {
        let source=format!("Class Base\nEnd Class\nClass Leaf Extend Base\nPublic Sub CopyItem(ByVal other As Leaf)\nEnd Sub\nEnd Class\nClass Sibling Extend Base\nEnd Class\nSub Main()\nDim item As Leaf\nDim baseItem As Base\nDim siblingItem As Sibling\nSet item = New Leaf\nCall item.CopyItem({argument})\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains("incompatible Class parameter type"),"{err}");
    }
}

#[test]
fn abstract_class_allows_concrete_descendant_allocation(){
    let source="Public Abstract Class Base\nPublic Value As Long\nPublic Virtual Sub Show()\nPrint Value\nEnd Sub\nEnd Class\nAbstract Class Middle Extend Base\nEnd Class\nClass Leaf Extend Middle\nEnd Class\nSub Main()\nDim item As Base\nSet item = New Leaf\nitem.Value = 42\nCall item.Show()\nPrint TypeName(item)\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-abstract-class-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"42\nLEAF\n");
}

#[test]
fn abstract_class_rejects_direct_allocation(){
    for name in ["Base","Middle"] {
        let source=format!("Abstract Class Base\nEnd Class\nPrivate Abstract Class Middle Extend Base\nEnd Class\nSub Main()\nDim item As Base\nSet item = New {name}\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains("cannot instantiate an Abstract Class"),"{err}");
    }
}

#[test]
fn abstract_method_dispatches_to_concrete_override(){
    let source="Abstract Class Base\nPublic Abstract Sub Show()\nEnd Class\nAbstract Class Middle Extend Base\nEnd Class\nClass Leaf Extend Middle\nPublic Override Sub Show()\nPrint 42\nEnd Sub\nEnd Class\nSub Main()\nDim item As Base\nSet item = New Leaf\nCall item.Show()\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-abstract-method-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"42\n");
}
#[test]
fn abstract_methods_require_concrete_implementation(){
    for (classes,expected) in [
        ("Class Base\nPublic Abstract Sub Show()\nEnd Class\n","Abstract methods require an Abstract Class"),
        ("Abstract Class Base\nPublic Abstract Sub Show()\nEnd Class\nClass Leaf Extend Base\nEnd Class\n","concrete Class must implement inherited Abstract method"),
        ("Abstract Class Base\nPublic Abstract Sub Show()\nEnd Class\nClass Leaf Extend Base\nPublic Override Sub Show()\nParent.Show()\nEnd Sub\nEnd Class\n","cannot call Abstract Parent method"),
    ]{
        let source=format!("{classes}Sub Main()\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected),"{err}");
    }
}

#[test]
fn abstract_function_uses_protected_virtual_hook(){
    let source="Abstract Class Base\nProtected Abstract Function Value(ByVal input As Long) As Long\nPublic Sub Show()\nPrint Value(21)\nEnd Sub\nEnd Class\nClass Leaf Extend Base\nProtected Final Function Value(ByVal input As Long) As Long\nValue = input * 2\nEnd Function\nEnd Class\nSub Main()\nDim item As Base\nSet item = New Leaf\nCall item.Show()\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-abstract-function-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"42\n");
}
#[test]
fn abstract_override_rejects_signature_and_visibility_changes(){
    for (declaration,expected) in [
        ("Public Override Function Value(ByVal input As Long) As Long","Override visibility mismatch"),
        ("Protected Override Function Value(ByRef input As Long) As Long","Override signature mismatch"),
        ("Protected Override Function Value(ByVal input As Long) As String","Override signature mismatch"),
    ]{
        let source=format!("Abstract Class Base\nProtected Abstract Function Value(ByVal input As Long) As Long\nEnd Class\nClass Leaf Extend Base\n{declaration}\nEnd Function\nEnd Class\nSub Main()\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected),"{err}");
    }
}

#[test]
fn constructors_and_destructors_follow_inheritance_order(){
    let source="Class Base\nPublic Value As Long\nPublic Sub New()\nPrint \"base new\"\nValue = 2\nEnd Sub\nPublic Sub Delete()\nPrint \"base delete\"\nPrint Value\nEnd Sub\nEnd Class\nClass Middle Extend Base\nEnd Class\nClass Leaf Extend Middle\nPublic Extra As Long\nPublic Sub New()\nCall Parent.New()\nPrint \"leaf new\"\nExtra = 7\nEnd Sub\nPublic Sub Delete()\nPrint \"leaf delete\"\nPrint Extra\nEnd Sub\nEnd Class\nClass Automatic Extend Base\nPublic Sub New()\nPrint \"automatic leaf new\"\nEnd Sub\nEnd Class\nSub Main()\nDim item As Base\nDim leafRef As Leaf\nSet leafRef = New Leaf\nSet item = leafRef\nDelete leafRef\nPrint IsObject(leafRef)\nPrint item.Value\nDelete item\nPrint TypeName(item)\nDim automatic As Automatic\nSet automatic = New Automatic\nDelete automatic\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-class-lifecycle-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"base new\nleaf new\nleaf delete\n7\nbase delete\n2\nFalse\n0\nOBJECT\nbase new\nautomatic leaf new\nbase delete\n2\n");
}

#[test]
fn deletion_runs_base_destructor_and_clears_receiver_after_script_error(){
    let source="Class Base\nPublic Sub Delete()\nPrint \"base delete\"\nEnd Sub\nEnd Class\nClass Leaf Extend Base\nPublic Sub Delete()\nPrint \"leaf delete\"\nError 9, \"failed destructor\"\nEnd Sub\nEnd Class\nSub Main()\nDim item As Leaf\nSet item = New Leaf\nOn Error Resume Next\nDelete item\nPrint IsObject(item)\nPrint Err\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-class-delete-error-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"leaf delete\nbase delete\nFalse\n9\n");
}

#[test]
fn lifecycle_methods_reject_parameters_functions_and_direct_calls(){
    for (classes,statement,expected) in [
        ("Class A\nPublic Sub New(ByVal value As Long)\nEnd Sub\nEnd Class","","New and Delete methods must be parameterless"),
        ("Class A\nPublic Function Delete() As Long\nDelete = 1\nEnd Function\nEnd Class","","New and Delete methods must be parameterless"),
        ("Class A\nPublic Sub Delete()\nEnd Sub\nEnd Class","a.Delete()","lifecycle methods cannot be called directly"),
        ("Class A\nPublic Sub New()\nEnd Sub\nEnd Class","Parent.New()","expected non-reserved identifier"),
    ]{
        let source=format!("{classes}\nSub Main()\nDim a As A\n{statement}\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        if !expected.is_empty(){assert!(err.to_ascii_lowercase().contains(&expected.to_ascii_lowercase()),"{err}");}
    }
}
