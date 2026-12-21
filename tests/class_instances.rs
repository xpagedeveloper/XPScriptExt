use std::process::Command;

#[test]
fn lifecycle_methods_reject_parameters_functions_and_direct_calls(){
    for (classes,statement,expected) in [
        ("Class A\nPublic Function Delete() As Long\nDelete = 1\nEnd Function\nEnd Class","","New and Delete methods must be parameterless"),
        ("Class A\nPublic Sub New(ByVal value As Long)\nEnd Sub\nEnd Class","","New and Delete methods must be parameterless"),
        ("Class A\nPublic Sub Delete()\nEnd Sub\nEnd Class","a.Delete()","lifecycle methods cannot be called directly"),
        ("Class A\nPublic Sub New()\nEnd Sub\nEnd Class","Parent.New()","Parent.New is invoked automatically"),
        ("Class Base\nEnd Class\nClass A Extend Base\nPublic Sub New()\nCall Parent.New()\nEnd Sub\nEnd Class","","Parent.New is invoked automatically"),
    ]{
        let source=format!("{classes}\nSub Main()\nDim a As A\n{statement}\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected),"{source}: {err}");
    }
}

#[test]
fn constructors_and_destructors_follow_inheritance_order(){
    let source="Class Base\nPublic Value As Long\nPublic Sub New()\nPrint \"base new\"\nValue = 2\nEnd Sub\nPublic Sub Delete()\nPrint \"base delete\"\nPrint Value\nEnd Sub\nEnd Class\nClass Middle Extend Base\nEnd Class\nClass Leaf Extend Middle\nPublic Extra As Long\nPublic Sub New()\nPrint \"leaf new\"\nExtra = 7\nEnd Sub\nPublic Sub Delete()\nPrint \"leaf delete\"\nPrint Extra\nEnd Sub\nEnd Class\nClass Automatic Extend Base\nPublic Sub New()\nPrint \"automatic leaf new\"\nEnd Sub\nEnd Class\nSub Main()\nDim item As Base\nDim leafRef As Leaf\nSet leafRef = New Leaf\nSet item = leafRef\nDelete leafRef\nPrint DataType(leafRef)\nPrint item.Value\nDelete item\nPrint TypeName(item)\nDim automatic As Automatic\nSet automatic = New Automatic\nDelete automatic\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-class-lifecycle-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"base new\nleaf new\nleaf delete\n7\nbase delete\n2\n9\n0\nOBJECT\nbase new\nautomatic leaf new\nbase delete\n2\n");
}

#[test]
fn deletion_runs_base_destructor_and_clears_receiver_after_script_error(){
    let source="Class Base\nPublic Sub Delete()\nPrint \"base delete\"\nEnd Sub\nEnd Class\nClass Leaf Extend Base\nPublic Sub Delete()\nPrint \"leaf delete\"\nError 9, \"failed destructor\"\nEnd Sub\nEnd Class\nSub Main()\nDim item As Leaf\nSet item = New Leaf\nOn Error Resume Next\nDelete item\nPrint DataType(item)\nPrint Err\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-class-delete-error-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"leaf delete\nbase delete\n9\n9\n");
}

#[test]
fn deletion_resets_each_class_before_base_and_repeated_alias_delete_is_noop(){
    let source="Class Base\nPublic Value As Long\nPublic Sub New()\nValue = 2\nEnd Sub\nPublic Sub Delete()\nPrint \"base delete\"\nPrint Value\nEnd Sub\nEnd Class\nClass Leaf Extend Base\nPublic Extra As Long\nPublic Sub New()\nExtra = 7\nEnd Sub\nPublic Sub Delete()\nPrint \"leaf delete\"\nPrint Extra\nEnd Sub\nEnd Class\nSub Main()\nDim item As Leaf\nDim aliasItem As Leaf\nSet item = New Leaf\nSet aliasItem = item\nDelete item\nPrint TypeName(item)\nPrint aliasItem.Value\nPrint aliasItem.Extra\nDelete aliasItem\nDelete aliasItem\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-class-delete-alias-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"leaf delete\n7\nbase delete\n2\nOBJECT\n0\n0\n");
}

#[test]
fn constructor_error_keeps_existing_set_target(){
    let source="Class Stable\nPublic Value As Long\nEnd Class\nClass Failing Extend Stable\nPublic Sub New()\nError 9, \"constructor failed\"\nEnd Sub\nEnd Class\nSub Main()\nDim item As Stable\nOn Error Resume Next\nSet item = New Stable\nSet item = New Failing\nPrint TypeName(item)\nPrint IsObject(item)\nPrint Err\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-class-constructor-error-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"STABLE\nTrue\n9\n");
}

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
        assert!(err.to_lowercase().contains(&expected.to_lowercase()),"{err}");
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
        ("Public Property Let Value(ByVal assigned As Long)\nEnd Property", "Property Let requires a matching Property Get"),
        ("Public Property Set ObjectRef(ByVal item As Variant)\nEnd Property", "Property Set parameter must be a Class reference"),
        ("Public Property Get Value(ByRef item As Long) As Long\nEnd Property", "Property Get parameters must be ByVal scalar values"),
        ("Public Property Let Value(item As Long)\nEnd Property", "Property Let requires a ByVal value parameter"),
    ] {
        let source = format!("Class Counter\n{declaration}\nEnd Class\nSub Main()\nEnd Sub\n");
        let err = xpscriptext::compile(&source).unwrap_err();
        assert!(err.to_lowercase().contains(&expected.to_lowercase()), "{err}");
    }
}

#[test]
fn read_only_property_get_returns_class_value_and_inherits(){
    let source="Class Base\nPrivate Value As Long\nPublic Property Get Count() As Long\nCount = Value\nEnd Property\nPublic Sub Increment()\nValue = Value + 1\nEnd Sub\nEnd Class\nClass Child Extend Base\nEnd Class\nSub Main()\nDim item As Base\nSet item = New Child\nPrint item.Count\nitem.Increment()\nPrint item.Count\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-class-property-get-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"0\n1\n");
}

#[test]
fn read_only_property_get_rejects_assignment_and_call_syntax(){
    for (statement,expected) in [
        ("item.Count = 1","Property Get is read-only"),
        ("Call item.Count()","Property Get must be read as a value"),
        ("Print item.Count","private Class method count"),
    ]{
        let visibility=if statement=="Print item.Count"{"Private"}else{"Public"};
        let source=format!("Class Counter\n{visibility} Property Get Count() As Long\nCount = 1\nEnd Property\nEnd Class\nSub Main()\nDim item As Counter\nSet item = New Counter\n{statement}\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected),"{statement}: {err}");
    }
}

#[test]
fn property_let_assigns_through_matching_scalar_accessor(){
    let source="Class Counter\nPrivate Value As Long\nPublic Property Get Count() As Long\nCount = Value\nEnd Property\nPublic Property Let Count(ByVal newValue As Long)\nValue = newValue\nEnd Property\nEnd Class\nClass Child Extend Counter\nEnd Class\nSub Main()\nDim item As Counter\nSet item = New Child\nPrint item.Count\nitem.Count = 42\nPrint item.Count\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-class-property-let-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"0\n42\n");
}

#[test]
fn property_let_requires_matching_get_signature_and_visibility(){
    for (accessors,expected) in [
        ("Public Property Get Value() As Long\nValue = 0\nEnd Property\nPublic Property Let Value(ByVal newValue As String)\nEnd Property", "Property accessor type mismatch"),
        ("Public Property Get Value() As Long\nValue = 0\nEnd Property\nProtected Property Let Value(ByVal newValue As Long)\nEnd Property", "Property accessor visibility mismatch"),
        ("Public Property Get Value(ByVal index As Long) As Long\nValue = index\nEnd Property\nPublic Property Let Value(ByVal newValue As Long)\nEnd Property", "Property accessor index signature mismatch"),
    ]{
        let err=xpscriptext::compile(&format!("Class Counter\n{accessors}\nEnd Class\nSub Main()\nEnd Sub\n")).unwrap_err();
        assert!(err.to_lowercase().contains(&expected.to_lowercase()),"{err}");
    }
}

#[test]
fn indexed_property_let_reads_and_writes_by_index(){
    let source="Class Table\nPrivate First As Long\nPrivate Second As Long\nPublic Property Get At(ByVal index As Long) As Long\nIf index = 1 Then\nAt = First\nElse\nAt = Second\nEnd If\nEnd Property\nPublic Property Let At(ByVal index As Long, ByVal newValue As Long)\nIf index = 1 Then\nFirst = newValue\nElse\nSecond = newValue\nEnd If\nEnd Property\nEnd Class\nSub Main()\nDim table As Table\nSet table = New Table\nPrint table.At(1)\ntable.At(1) = 42\ntable.At(2) = 7\nPrint table.At(1)\nPrint table.At(2)\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-class-indexed-property-let-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"0\n42\n7\n");
}

#[test]
fn indexed_property_let_rejects_mismatched_indices(){
    for declaration in ["Public Property Let At(ByVal newValue As Long)","Public Property Let At(ByVal row As Long, ByVal column As Long, ByVal newValue As Long)"]{
        let source=format!("Class Table\nPublic Property Get At(ByVal index As Long) As Long\nAt = index\nEnd Property\n{declaration}\nEnd Property\nEnd Class\nSub Main()\nEnd Sub\n");
        assert!(xpscriptext::compile(&source).unwrap_err().contains("Property accessor index signature mismatch"));
    }
    let source="Class Table\nPublic Property Get At(ByVal index As Long) As Long\nAt = index\nEnd Property\nPublic Property Let At(ByVal index As Long, ByVal newValue As Long)\nEnd Property\nEnd Class\nSub Main()\nDim table As Table\nSet table = New Table\ntable.At(1, 2) = 3\nEnd Sub\n";
    let err=xpscriptext::compile(source).unwrap_err();
    assert!(err.to_lowercase().contains("wrong argument count for property let at"),"{err}");
}

#[test]
fn property_set_assigns_class_references_and_inherits(){
    let source="Class Child\nPublic Value As Long\nEnd Class\nClass Holder\nPrivate Stored As Child\nPublic Property Set ChildRef(ByVal assigned As Child)\nSet Stored = assigned\nEnd Property\nPublic Property Get ChildValue() As Long\nChildValue = Stored.Value\nEnd Property\nEnd Class\nClass Extended Extend Holder\nEnd Class\nSub Main()\nDim holder As Holder\nDim child As Child\nSet holder = New Extended\nSet child = New Child\nchild.Value = 42\nSet holder.ChildRef = child\nPrint holder.ChildValue\nSet holder.ChildRef = New Child\nPrint holder.ChildValue\nSet holder.ChildRef = Nothing\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-class-property-set-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"42\n0\n");
}

#[test]
fn property_set_rejects_invalid_class_values(){
    for (value,expected) in [("other","incompatible Class assignment"),("New Other","incompatible Class assignment")]{
        let source=format!("Class Item\nEnd Class\nClass Other\nEnd Class\nClass Holder\nPublic Property Set ObjectRef(ByVal target As Item)\nEnd Property\nEnd Class\nSub Main()\nDim holder As Holder\nDim other As Other\nSet holder = New Holder\nSet other = New Other\nSet holder.ObjectRef = {value}\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected),"{err}");
    }
    for declaration in ["ByRef assigned As Item","ByVal assigned As Long"]{
        let source=format!("Class Item\nEnd Class\nClass Holder\nPublic Property Set ObjectRef({declaration})\nEnd Property\nEnd Class\nSub Main()\nEnd Sub\n");
        assert!(xpscriptext::compile(&source).unwrap_err().contains("Property Set"));
    }
    let source="Class Item\nEnd Class\nClass Holder\nPrivate Property Set ObjectRef(ByVal assigned As Item)\nEnd Property\nEnd Class\nSub Main()\nDim holder As Holder\nDim item As Item\nSet holder = New Holder\nSet item = New Item\nSet holder.ObjectRef = item\nEnd Sub\n";
    let err=xpscriptext::compile(source).unwrap_err();
    assert!(err.to_lowercase().contains("private class method objectref"),"{err}");
}

#[test]
fn parameterized_scalar_property_get_evaluates_arguments(){
    let source="Class Counter\nPublic Property Get Add(ByVal amount As Long) As Long\nAdd = amount + 40\nEnd Property\nEnd Class\nSub Main()\nDim item As Counter\nSet item = New Counter\nPrint item.Add(2)\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-class-property-args-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"42\n");
}

#[test]
fn parameterized_scalar_property_get_rejects_bad_arguments(){
    for (statement,expected) in [
        ("Print item.Add()","wrong argument count for Property Get Add"),
        ("Print item.Add(1, 2)","wrong argument count for Property Get Add"),
    ]{
        let source=format!("Class Counter\nPublic Property Get Add(ByVal amount As Long) As Long\nAdd = amount\nEnd Property\nEnd Class\nSub Main()\nDim item As Counter\nSet item = New Counter\n{statement}\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.to_lowercase().contains(&expected.to_lowercase()),"{err}");
    }
    let source="Class Counter\nPublic Property Get Add(ByVal amount As Long) As Long\nAdd = amount\nEnd Property\nEnd Class\nSub Main()\nDim item As Counter\nSet item = New Counter\nPrint item.Add(\"x\")\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-class-property-args-invalid-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(!output.status.success());
    let source="Class Counter\nPublic Property Get Add(ByRef amount As Long) As Long\nAdd = amount\nEnd Property\nEnd Class\nSub Main()\nEnd Sub\n";
    assert!(xpscriptext::compile(source).unwrap_err().contains("Property Get parameters must be ByVal scalar values"));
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
        .output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"12\n5\n");
}

#[test]
fn class_function_sibling_byref_aliases_private_field() {
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext"))
        .args(["run","tests/fixtures/class-function-byref.xps"])
        .output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"7\n7\n");
}

#[test]
fn class_function_sibling_byref_rejects_incompatible_storage() {
    for (declaration, argument, expected) in [
        ("Dim other As String", "other", "ByRef type mismatch"),
        ("", "TextValue", "ByRef Class field type mismatch"),
    ] {
        let source = format!("Option Declare\nClass Counter\nPrivate TextValue As String\nPrivate Function Increase(ByRef amount As Long) As Long\nIncrease = amount\nEnd Function\nPublic Sub Show()\n{declaration}\nPrint Increase({argument})\nEnd Sub\nEnd Class\nSub Main()\nDim counter As Counter\nSet counter = New Counter\ncounter.Show()\nEnd Sub\n");
        let err = xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected), "{err}");
    }
}

#[test]
fn class_function_sibling_byref_repeated_alias_and_default_parameter() {
    let source = "Option Declare\nClass Counter\nPrivate Value As Long\nPrivate Function Change(first As Long, ByRef second As Long) As Long\nfirst = first + 2\nsecond = second + 3\nChange = first\nEnd Function\nPublic Sub Show()\nValue = 1\nPrint Change(Value, Value)\nPrint Value\nEnd Sub\nEnd Class\nSub Main()\nDim counter As Counter\nSet counter = New Counter\ncounter.Show()\nEnd Sub\n";
    let path = std::env::temp_dir().join(format!("xpscriptext-class-function-alias-{}.xps", std::process::id()));
    std::fs::write(&path, source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(&path);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"), "6\n6\n");
}


#[test]
fn object_graph_copy_runtime_preserves_identity_and_isolation() {
    let source = xpscriptext::compile("Sub Main()\nEnd Sub\n").unwrap();
    let runtime = r#"
#[test]
fn graph_copy_regression() {
    let root = object_new(vec![slot(V::Long(42)), slot(V::Empty), slot(V::Empty)]);
    let child = object_new(vec![slot(V::Long(7)), slot(V::Empty)]);
    object_set_child(Some(root.clone()), 1, Some(child.clone()));
    object_set_child(Some(root.clone()), 2, Some(child.clone()));
    object_set_child(Some(child.clone()), 1, Some(root.clone()));
    let copied = object_copy(Some(root.clone())).unwrap();
    let first = object_child(Some(copied.clone()), 1).unwrap();
    let second = object_child(Some(copied.clone()), 2).unwrap();
    assert!(Rc::ptr_eq(&first, &second));
    assert!(!Rc::ptr_eq(&first, &child));
    assert!(Rc::ptr_eq(&object_child(Some(first.clone()), 1).unwrap(), &copied));
    put(&first[0], T::Long, V::Long(99));
    assert!(matches!(get(&child[0]), V::Long(7)));
    assert!(matches!(get(&second[0]), V::Long(99)));
    object_set_child(Some(root.clone()), 1, Some(root.clone()));
    let copied = object_copy(Some(root)).unwrap();
    assert!(Rc::ptr_eq(&object_child(Some(copied.clone()), 1).unwrap(), &copied));
    assert!(object_copy(None).is_none());
}
"#;
    let dir = std::env::temp_dir().join(format!("xpscriptext-graph-copy-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("graph.rs");
    let binary = dir.join(format!("graph{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&path, format!("{source}\n{runtime}")).unwrap();
    let build = Command::new("rustc").arg("--edition=2021").arg("--test").arg(&path).arg("-o").arg(&binary).output().unwrap();
    assert!(build.status.success(), "{}", String::from_utf8_lossy(&build.stderr));
    let result = Command::new(&binary).arg("graph_copy_regression").output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(result.status.success(), "{}\n{}", String::from_utf8_lossy(&result.stdout), String::from_utf8_lossy(&result.stderr));
}

#[test]
fn class_byval_parameter_isolates_mutation() {
    let source = "Class Counter\nPublic Value As Long\nPublic Sub Change(ByVal other As Counter)\nother.Value = 99\nEnd Sub\nEnd Class\nSub Main()\nDim a As Counter\nSet a = New Counter\na.Value = 7\na.Change(a)\nPrint a.Value\nEnd Sub\n";
    let path = std::env::temp_dir().join(format!("xpscriptext-class-byval-{}.xps", std::process::id()));
    std::fs::write(&path, source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(&path);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"), "7\n");
}


#[test]
fn class_byval_rejects_incompatible_arguments() {
    for argument in ["other", "42"] {
        let source = format!("Class Counter\nPublic Sub Change(ByVal value As Counter)\nEnd Sub\nEnd Class\nClass Other\nPublic Value As Long\nEnd Class\nSub Main()\nDim a As Counter\nDim other As Other\nSet a = New Counter\na.Change({argument})\nEnd Sub\n");
        let err = xpscriptext::compile(&source).unwrap_err();
        let expected = if argument == "other" { "incompatible Class parameter type" } else { "ByVal Class parameter requires a Class reference" };
        assert!(err.contains(expected), "{err}");
    }
}


#[test]
fn class_byval_preserves_shared_edges_and_cycles() {
    let source = "Class Node\nPublic Value As Long\nPublic LeftNode As Node\nPublic RightNode As Node\nPublic Sub Change(ByVal other As Node)\nother.LeftNode.Value = 99\nPrint other.RightNode.Value\nother.LeftNode.LeftNode.Value = 88\nPrint other.Value\nEnd Sub\nEnd Class\nSub Main()\nDim root As Node\nDim child As Node\nSet root = New Node\nSet child = New Node\nroot.Value = 7\nchild.Value = 8\nSet root.LeftNode = child\nSet root.RightNode = child\nSet child.LeftNode = root\nroot.Change(root)\nPrint root.Value\nPrint child.Value\nEnd Sub\n";
    let path = std::env::temp_dir().join(format!("xpscriptext-class-byval-graph-{}.xps", std::process::id()));
    std::fs::write(&path, source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(&path);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"), "99\n88\n7\n8\n");
}


#[test]
fn sibling_function_copies_class_byval_argument() {
    let source = "Class Counter\nPublic Value As Long\nPrivate Function Change(ByVal other As Counter) As Long\nother.Value = 99\nChange = other.Value\nEnd Function\nPublic Sub Run(ByRef result As Long)\nDim local As Counter\nSet local = New Counter\nlocal.Value = 7\nresult = Change(local)\nPrint local.Value\nEnd Sub\nEnd Class\nSub Main()\nDim a As Counter\nDim result As Long\nSet a = New Counter\na.Run(result)\nPrint result\nEnd Sub\n";
    let path = std::env::temp_dir().join(format!("xpscriptext-class-byval-sibling-{}.xps", std::process::id()));
    std::fs::write(&path, source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(&path);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"), "7\n99\n");
}


#[test]
fn class_byval_preserves_nothing_and_local_rebinding() {
    let source = "Class Counter\nPublic Value As Long\nPublic Sub Change(ByVal other As Counter)\nSet other = New Counter\nother.Value = 99\nPrint other.Value\nEnd Sub\nEnd Class\nSub Main()\nDim a As Counter\nDim b As Counter\nSet a = New Counter\na.Value = 7\na.Change(b)\nPrint TypeName(b)\na.Change(a)\nPrint a.Value\nEnd Sub\n";
    let path = std::env::temp_dir().join(format!("xpscriptext-class-byval-rebind-{}.xps", std::process::id()));
    std::fs::write(&path, source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _ = std::fs::remove_file(&path);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"), "99\nOBJECT\n99\n7\n");
}


#[test]
fn class_inheritance_ancestry_diagnostics() {
    for (declarations, expected) in [
        ("Class Child Extend Missing\nEnd Class", "unknown base Class"),
        ("Class Node Extend Node\nEnd Class", "circular Class inheritance"),
        ("Class First Extend Second\nEnd Class\nClass Second Extend First\nEnd Class", "circular Class inheritance"),
        ("Class First Extend Second\nEnd Class\nClass Second Extend Third\nEnd Class\nClass Third Extend First\nEnd Class", "circular Class inheritance"),
    ] {
        let source = format!("{declarations}\nSub Main()\nEnd Sub\n");
        let err = xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected), "{err}");
    }
}

#[test]
fn inherited_field_layout_and_upcasts() {
    let source="Class Base\nPublic Id As Long\nEnd Class\nClass Child Extend Base\nPublic Value As Long\nEnd Class\nClass Leaf Extend Child\nPublic Status As Long\nEnd Class\nSub Main()\nDim item As Base\nDim leaf As Leaf\nSet leaf = New Leaf\nleaf.Id = 42\nleaf.Value = 7\nleaf.Status = 9\nSet item = leaf\nPrint item.Id\nPrint TypeName(item)\nitem.Id = 43\nPrint leaf.Id\nPrint leaf.Value\nPrint leaf.Status\nSet item = New Leaf\nPrint TypeName(item)\nPrint item.Id\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-inheritance-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"42\nLEAF\n43\n7\n9\nLEAF\n0\n");
}


#[test]
fn inheritance_rejects_invalid_access_and_assignments() {
    for (statement, expected) in [
        ("Set child = base", "incompatible Class assignment"),
        ("Set child = New Base", "incompatible Class assignment"),
        ("Set child = New Sibling", "incompatible Class assignment"),
        ("Print child.Secret", "private Class field"),
        ("Print base.Value", "unknown Class field"),
    ] {
        let source=format!("Class Base\nPrivate Secret As Long\nEnd Class\nClass Child Extend Base\nPublic Value As Long\nEnd Class\nClass Sibling Extend Base\nEnd Class\nSub Main()\nDim base As Base\nDim child As Child\n{statement}\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected), "{statement}: {err}");
    }
    let source="Class Base\nPublic Value As Long\nEnd Class\nClass Middle Extend Base\nEnd Class\nClass Leaf Extend Middle\nPublic Value As Long\nEnd Class\nSub Main()\nEnd Sub\n";
    assert!(xpscriptext::compile(source).unwrap_err().contains("duplicate inherited Class member"));
}


#[test]
fn inherited_reference_fields_preserve_polymorphic_identity() {
    let source="Class Base\nPublic Value As Long\nPublic Link As Base\nEnd Class\nClass Child Extend Base\nPublic Extra As Long\nEnd Class\nSub Main()\nDim a As Child\nDim b As Child\nDim alias As Base\nSet a = New Child\nSet b = New Child\nb.Value = 42\nSet a.Link = b\nSet alias = a.Link\nPrint TypeName(alias)\nPrint alias.Value\nalias.Value = 43\nPrint b.Value\nSet a.Link = Nothing\nPrint TypeName(alias)\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-inherited-reference-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"CHILD\n42\n43\nCHILD\n");
}

#[test]
fn inherited_methods_and_protected_members() {
    let source="Class Base\nProtected Amount As Long\nProtected Sub Increment()\nAmount = Amount + 1\nEnd Sub\nProtected Function Read() As Long\nRead = Amount\nEnd Function\nPublic Sub Show()\nPrint Amount\nEnd Sub\nEnd Class\nClass Middle Extend Base\nEnd Class\nClass Leaf Extend Middle\nPublic Sub Execute()\nAmount = 41\nCall Increment()\nPrint Read()\nEnd Sub\nEnd Class\nSub Main()\nDim item As Leaf\nDim alias As Base\nSet item = New Leaf\nCall item.Execute()\nSet alias = item\nCall alias.Show()\nCall item.Show()\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-inherited-methods-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"42\n42\n42\n");
}

#[test]
fn inherited_method_visibility_diagnostics() {
    for (statement, expected) in [("Print item.Amount","protected Class field"),("Call item.Hidden()","protected Class method"),("Call item.Secret()","private Class method")] {
        let source=format!("Class Base\nProtected Amount As Long\nProtected Sub Hidden()\nEnd Sub\nPrivate Sub Secret()\nEnd Sub\nEnd Class\nClass Child Extend Base\nEnd Class\nSub Main()\nDim item As Child\n{statement}\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected),"{statement}: {err}");
    }
}

#[test]
fn virtual_dispatch_uses_concrete_class_and_sibling_hooks() {
    let source="Class Base\nPublic Virtual Sub Execute()\nPrint 1\nEnd Sub\nProtected Virtual Function Hook() As Long\nHook = 10\nEnd Function\nPublic Sub Run()\nCall Execute()\nPrint Hook()\nEnd Sub\nEnd Class\nClass Child Extend Base\nPublic Override Sub Execute()\nPrint 2\nEnd Sub\nProtected Override Function Hook() As Long\nHook = 20\nEnd Function\nEnd Class\nClass Leaf Extend Child\nEnd Class\nSub Main()\nDim item As Base\nSet item = New Base\nCall item.Run()\nSet item = New Leaf\nCall item.Execute()\nCall item.Run()\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-virtual-dispatch-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"1\n10\n2\n2\n20\n");
}

#[test]
fn non_virtual_public_entry_point_uses_protected_virtual_validation_hook() {
    let source="Class Base\nProtected Virtual Function IsValid(ByVal value As Long) As Boolean\nIsValid = value > 0\nEnd Function\nPublic Sub Submit(ByVal value As Long)\nIf IsValid(value) Then\nPrint \"accepted\"\nElse\nError 5, \"rejected\"\nEnd If\nEnd Sub\nEnd Class\nClass Child Extend Base\nProtected Override Function IsValid(ByVal value As Long) As Boolean\nIsValid = value >= 10\nEnd Function\nEnd Class\nSub Main()\nDim item As Base\nSet item = New Child\nOn Error Resume Next\nCall item.Submit(5)\nPrint Err\nCall item.Submit(10)\nPrint Err\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-protected-hook-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"5\naccepted\n5\n");
}

#[test]
fn public_entry_point_cannot_be_overridden_and_hook_is_not_publicly_callable() {
    for (classes, statement, expected) in [
        ("Class Base\nPublic Sub Submit()\nEnd Sub\nEnd Class\nClass Child Extend Base\nPublic Override Sub Submit()\nEnd Sub\nEnd Class", "", "non-virtual"),
        ("Class Base\nProtected Virtual Sub Hook()\nEnd Sub\nEnd Class", "Call item.Hook()", "protected Class method"),
    ] {
        let source=format!("{classes}\nSub Main()\nDim item As Base\n{statement}\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected),"{source}: {err}");
    }
}

#[test]
fn invalid_virtual_overrides_are_rejected() {
    for (base,child,expected) in [
        ("Public Sub Run()\nEnd Sub","Public Override Sub Run()\nEnd Sub","non-virtual"),
        ("Public Virtual Sub Run()\nEnd Sub","Public Override Sub Missing()\nEnd Sub","requires an inherited method"),
        ("Public Virtual Sub Run()\nEnd Sub","Protected Override Sub Run()\nEnd Sub","visibility mismatch"),
        ("Public Virtual Sub Run(ByVal x As Long)\nEnd Sub","Public Override Sub Run(ByRef x As Long)\nEnd Sub","signature mismatch"),
        ("Public Virtual Sub Run()\nEnd Sub","Public Sub Run()\nEnd Sub","duplicate inherited Class member"),
    ] {
        let source=format!("Class Base\n{base}\nEnd Class\nClass Child Extend Base\n{child}\nEnd Class\nSub Main()\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected),"{err}");
    }
}

#[test]
fn parent_calls_bypass_overrides_and_keep_order_and_function_results(){
    let source="Class Base\nPublic Virtual Sub Steps()\nPrint 1\nEnd Sub\nPublic Virtual Function Value() As Long\nValue = 10\nEnd Function\nPublic Sub PrintValue()\nPrint Value()\nEnd Sub\nEnd Class\nClass Child Extend Base\nPublic Override Sub Steps()\nPrint 2\nCall Parent.Steps()\nPrint 3\nEnd Sub\nPublic Override Function Value() As Long\nValue = Parent.Value() + 5\nEnd Function\nPublic Sub ShowValue()\nPrint Value()\nEnd Sub\nEnd Class\nSub Main()\nDim item As Base\nSet item = New Child\nitem.Steps()\nCall item.PrintValue()\nDim childItem As Child\nSet childItem = New Child\nCall childItem.ShowValue()\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-parent-call-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"2\n1\n3\n15\n15\n");
}

#[test]
fn parent_calls_require_class_method_and_inherited_target(){
    for (source,expected) in [
        ("Sub Main()\nParent.Run()\nEnd Sub\n","only valid inside Class methods"),
        ("Class Base\nEnd Class\nClass Child Extend Base\nPublic Sub Run()\nParent.Missing()\nEnd Sub\nEnd Class\nSub Main()\nEnd Sub\n","unknown Class method"),
        ("Class Base\nEnd Class\nPublic Class Child Extend Base\nPublic Sub Run()\nParent.Run()\nEnd Sub\nEnd Class\nSub Main()\nEnd Sub\n","unknown Class method"),
    ]{
        let err=xpscriptext::compile(source).unwrap_err();
        assert!(err.contains(expected),"{err}");
    }
}

#[test]
fn parent_calls_resolve_an_inherited_implementation(){
    let source="Class Root\nPublic Virtual Sub Show()\nPrint 4\nEnd Sub\nEnd Class\nClass Middle Extend Root\nEnd Class\nClass Leaf Extend Middle\nPublic Override Sub Show()\nParent.Show()\nEnd Sub\nEnd Class\nSub Main()\nDim item As Root\nSet item = New Leaf\nitem.Show()\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-parent-inherited-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"4\n");
}


#[test]
fn final_override_preserves_virtual_dispatch(){
    let source="Class Base\nPublic Virtual Sub Run()\nPrint 1\nEnd Sub\nEnd Class\nClass Child Extend Base\nPublic Final Sub Run()\nParent.Run()\nPrint 2\nEnd Sub\nEnd Class\nClass Leaf Extend Child\nEnd Class\nSub Main()\nDim item As Base\nSet item = New Leaf\nCall item.Run()\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-final-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"1\n2\n");
}

#[test]
fn final_override_rejects_descendant_overrides(){
    for modifier in ["Override","Final"] {
        let source=format!("Class Base\nPublic Virtual Sub Run()\nEnd Sub\nEnd Class\nClass Child Extend Base\nPublic Final Sub Run()\nEnd Sub\nEnd Class\nClass Middle Extend Child\nEnd Class\nClass Leaf Extend Middle\nPublic {modifier} Sub Run()\nEnd Sub\nEnd Class\nSub Main()\nEnd Sub\n");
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
fn virtual_property_accessors_dispatch_to_concrete_class(){
    let source="Class Base\nPublic Value As Long\nPublic Virtual Property Get Score() As Long\nScore = Value\nEnd Property\nPublic Virtual Property Let Score(ByVal amount As Long)\nValue = amount\nEnd Property\nEnd Class\nClass Child Extend Base\nPublic Override Property Get Score() As Long\nScore = Value + 1\nEnd Property\nPublic Override Property Let Score(ByVal amount As Long)\nValue = amount + 10\nEnd Property\nEnd Class\nSub Main()\nDim item As Base\nSet item = New Child\nitem.Score = 31\nPrint item.Score\nEnd Sub\n";
    let path=std::env::temp_dir().join(format!("xpscriptext-virtual-property-{}.xps",std::process::id()));
    std::fs::write(&path,source).unwrap();
    let output=Command::new(env!("CARGO_BIN_EXE_xpscriptext")).arg("run").arg(&path).output().unwrap();
    let _=std::fs::remove_file(&path);
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    assert_eq!(String::from_utf8_lossy(&output.stdout).replace("\r\n","\n"),"42\n");
}

#[test]
fn virtual_property_accessors_reject_bad_overrides(){
    for (declaration,expected) in [
        ("Public Override Property Get Score() As String\nScore = \"x\"\nEnd Property","Override signature mismatch"),
        ("Public Override Property Get Score() As Long\nScore = 1\nEnd Property\nPublic Override Property Let Score(ByVal amount As String)\nEnd Property","Property accessor type mismatch"),
    ]{
        let source=format!("Class Base\nPublic Virtual Property Get Score() As Long\nScore = 1\nEnd Property\nPublic Virtual Property Let Score(ByVal amount As Long)\nEnd Property\nEnd Class\nClass Child Extend Base\n{declaration}\nEnd Class\nSub Main()\nEnd Sub\n");
        let err=xpscriptext::compile(&source).unwrap_err();
        assert!(err.contains(expected),"{err}");
    }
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
