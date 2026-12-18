use xpscriptext::{ast::{ClassFieldType,Ty},compile,lexer,parser};

#[test]
fn class_fields_resolve_without_expanding_objects(){
    let source=include_str!("fixtures/class-declarations.xps");
    let program=parser::parse(lexer::lex(source).unwrap()).unwrap();
    let node=&program.classes[0];
    assert_eq!(node.public,Some(true));
    assert_eq!(node.fields[0].name,"labeltext");
    assert!(node.fields[0].public);
    assert!(matches!(node.fields[0].ty,ClassFieldType::Value(Ty::String)));
    assert!(!node.fields[1].public);
    assert!(matches!(node.fields[1].ty,ClassFieldType::Reference(0)));
    assert!(matches!(node.fields[2].ty,ClassFieldType::Reference(1)));
    assert_eq!(program.classes[1].public,Some(false));
    assert!(matches!(program.classes[1].fields[0].ty,ClassFieldType::Reference(0)));
    compile(source).unwrap();
}

#[test]
fn invalid_classes_and_value_cycles_are_rejected(){
    for (declaration,error) in [
        ("Class A\nEnd Class\nClass a\nEnd Class","duplicate or reserved Class"),
        ("Class Long\nEnd Class","reserved Class"),
        ("Type A\nx As Long\nEnd Type\nClass a\nEnd Class","reserved Class"),
        ("Class A\nEnd Class\nType a\nx As Long\nEnd Type","reserved Type"),
        ("Class A\nPublic x As Long\nPrivate X As String\nEnd Class","duplicate Class field"),
        ("Class A\nPrivate x As Missing\nEnd Class","unsupported Class field type"),
        ("Class A\nEnd Type","expected class"),
        ("Class A\nSub Run()\nEnd Sub\nEnd Class","expected Public or Private"),
        ("Type A\nchild As A\nEnd Type","cyclic Type"),
    ]{
        let message=compile(&format!("{declaration}\nSub Main()\nPrint 1\nEnd Sub\n")).unwrap_err();
        assert!(message.contains(error),"{declaration}: {message}");
    }
}

#[test]
fn class_function_signature_is_parsed_but_codegen_is_explicitly_rejected() {
    let source="Class Counter\nPrivate value As Long\nPublic Function Read() As Long\nRead = value\nEnd Function\nEnd Class\nSub Main()\nPrint 1\nEnd Sub\n";
    let program=parser::parse(lexer::lex(source).unwrap()).unwrap();
    let method=&program.classes[0].methods[0];
    assert!(method.public);
    assert_eq!(method.procedure.name,"read");
    assert_eq!(method.procedure.returns,Some(Ty::Long));
    let error=compile(source).unwrap_err();
    assert!(error.contains("Class Function code generation is not supported yet"),"{error}");
}
