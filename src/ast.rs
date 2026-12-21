#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ty { Byte, Integer, Long, Single, Double, Boolean, String, Variant, Currency, Date, Record(usize) }
impl Ty {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "byte" => Self::Byte, "integer" => Self::Integer, "long" => Self::Long,
            "single" => Self::Single, "double" => Self::Double,
            "boolean" => Self::Boolean, "string" => Self::String, "variant" => Self::Variant, "currency" => Self::Currency, "date" => Self::Date, _ => return None,
        })
    }
}
#[derive(Clone, Debug)]
pub enum Expr {
    Int(i64), Float(f64, String), Text(String), Bool(bool), Null, Empty, Var(String),
    IndexedMember(String, Vec<Expr>, Vec<String>, Option<Vec<Expr>>), ParentCall(String, Vec<Expr>),
    Member(String, Vec<String>), MemberIndex(String, Vec<String>, Vec<Expr>), Call(String, Vec<Expr>), Unary(String, Box<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
}
#[derive(Clone, Debug)]
pub enum ObjectSource { New(String), Variable(String), Nothing }
#[derive(Clone, Debug)]
pub enum Stmt {
    DimObject(String,usize), StaticObject(String,usize),
    SetObject(String,ObjectSource),
    DeleteObject(String),
    IndexedMemberAssign(Expr, Expr),
    IndexedMemberReDim { target:Expr, ty:Option<Ty>, bounds:Vec<(Expr,Expr)>, preserve:bool },
    IndexedMemberErase(Expr),
    MemberAssign(String, Vec<String>, Expr),
    MemberArrayAssign(String, Vec<String>, Vec<Expr>, Expr),
    MemberReDim { name:String, path:Vec<String>, ty:Option<Ty>, bounds:Vec<(Expr,Expr)>, preserve:bool },
    MemberErase(String, Vec<String>),
    DimList(String, Ty),
    StaticList(String, Ty),
    DimArray { name:String, ty:Ty, bounds:Vec<(Expr,Expr)> },
    ReDim { name:String, ty:Option<Ty>, bounds:Vec<(Expr,Expr)>, preserve:bool },
    ArrayAssign { name:String, indices:Vec<Expr>, value:Expr },
    Erase(String),
    EraseElement(String, Vec<Expr>),
    Const(String, Option<Ty>, Expr),
    Static(String, Ty, Option<Vec<(Expr,Expr)>>),
    Dim(String, Ty), Assign(String, Expr), Print(Expr), Call(String, Vec<Expr>), CallMethod(String, Vec<String>, Vec<Expr>), ParentCall(String, Vec<Expr>), Exit,
    If { branches: Vec<(usize, Expr, Block)>, otherwise: Block },
    Select { selector: Expr, cases: Vec<CaseArm>, otherwise: Block },
    ForAll { variable:String, collection:Expr, body:Block },
    For { variable: String, start: Expr, end: Expr, step: Expr, body: Block },
    While { condition: Expr, body: Block },
    Do { before: Option<(bool, Expr)>, after: Option<(bool, Expr)>, after_line: usize, body: Block },
    ExitLoop(LoopKind),
    Label(String), GoTo(String), GoSub(String), Return,
    Raise { number: Expr, description: Option<Expr> },
    OnError { number: Option<Expr>, target: Option<String> },
    OnErrorResumeNext, Resume(ResumeTarget),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopKind { For, ForAll, While, Do }
#[derive(Clone, Debug)]
pub enum ResumeTarget { Current, Next, Label(String) }
#[derive(Clone, Debug)]
pub enum CaseCondition { Equal(Expr), Range(Expr,Expr), Rel(String,Expr) }
#[derive(Clone, Debug)]
pub struct CaseArm { pub line:usize, pub conditions:Vec<CaseCondition>, pub body:Block }
pub type Block = Vec<(usize, Stmt)>;
#[derive(Clone, Debug)]
pub struct Param { pub name: String, pub ty: Ty, pub class_id: Option<usize>, pub by_ref: bool, pub array:bool, pub list:bool }
#[derive(Clone, Debug)]
pub struct Procedure {
    pub name: String, pub spelling: String, pub params: Vec<Param>, pub returns: Option<Ty>,
    pub body: Block,
    pub static_locals: bool,
}
#[derive(Clone, Debug)]
pub struct RecordDecl { pub name:String, pub fields:Vec<(String,Ty,Option<Vec<(Expr,Expr)>>)> }
#[derive(Clone, Debug)]
pub enum ClassFieldType { Value(Ty), Reference(usize) }
#[derive(Clone, Debug)]
pub struct ClassField { pub name:String, pub public:bool, pub protected:bool, pub ty:ClassFieldType }
#[derive(Clone, Debug)]
pub struct ClassDecl { pub abstract_class:bool, pub base:Option<usize>, pub name:String, pub public:Option<bool>, pub fields:Vec<ClassField>, pub methods:Vec<ClassMethod> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassDispatch { Static, Virtual, Override, Final, Abstract }
#[derive(Clone, Debug)]
pub struct ClassMethod { pub public:bool, pub protected:bool, pub dispatch:ClassDispatch, pub property_get:bool, pub property_let:bool, pub property_set:bool, pub procedure:Procedure }
#[derive(Clone, Debug)]
pub struct Program { pub module_objects:Vec<(usize,String,usize)>, pub classes:Vec<ClassDecl>, pub records:Vec<RecordDecl>, pub module_variables: Vec<(usize, String, Ty, Option<Vec<(Expr,Expr)>>, bool)>, pub constants: Vec<(usize, String, Option<Ty>, Expr)>, pub procedures: Vec<Procedure>, pub charset: crate::charset::Charset, pub compare_no_case: bool }
