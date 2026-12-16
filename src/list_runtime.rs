// Native lists use hashed lookup and preserve insertion order separately.
#[derive(Clone, Debug)]
struct BasicList {
    element:T,
    values:std::collections::HashMap<String,V>,
    order:Vec<String>,
}
fn list_new(element:T)->V{
    V::List(Rc::new(RefCell::new(BasicList{element,values:std::collections::HashMap::new(),order:Vec::new()})))
}
fn list_ref(value:&V)->Rc<RefCell<BasicList>>{
    if let V::List(list)=value{list.clone()}else{script_error(13,"value is not a list")}
}
fn list_get(value:V,tag:V)->V{
    list_get_key(&value,&text(&tag))
}
fn list_get_key(value:&V,key:&str)->V{
    let list=list_ref(value);
    let list=list.borrow();
    list.values.get(key).cloned().unwrap_or_else(||script_error(9,"list element does not exist"))
}
fn list_set(value:V,tag:V,new_value:V){
    let key=text(&tag);
    let list=list_ref(&value);
    let mut list=list.borrow_mut();
    if matches!(&new_value,V::Array(_)|V::List(_)|V::Record(..)){script_error(13,"nested collection values are not supported");}
    let new_value=assign_value(list.element,new_value);
    if !list.values.contains_key(&key){
        list.values.try_reserve(1).unwrap_or_else(|_|script_error(6,"list allocation failed"));
        list.order.try_reserve(1).unwrap_or_else(|_|script_error(6,"list allocation failed"));
        list.order.push(key.clone());
    }
    list.values.insert(key,new_value);
}

fn list_contains(value:V,tag:V)->bool{
    list_has_key(&value,&text(&tag))
}
fn list_has_key(value:&V,key:&str)->bool{
    list_ref(value).borrow().values.contains_key(key)
}
fn list_erase(value:V,tag:V){
    let key=text(&tag);
    let list=list_ref(&value);
    let mut list=list.borrow_mut();
    if list.values.remove(&key).is_some(){list.order.retain(|tag|tag!=&key);}
}
fn list_clear(value:V){
    let list=list_ref(&value);
    let mut list=list.borrow_mut();
    list.values.clear();
    list.order.clear();
}

fn list_tags(value:&V)->Vec<String>{
    list_ref(value).borrow().order.clone()
}
fn list_tag(alias:&Slot)->V{
    if let Slot::ListElement(_,tag)=alias{V::Str(tag.clone())}else{script_error(13,"ListTag requires a list alias")}
}
// CFG snapshots retain keys, not element values. The list and cursor are
// independent hidden slots so GoSub and Resume can restore iteration state.
fn list_tag_snapshot(value:&V)->V{
    let data=list_tags(value).into_iter().map(V::Str).collect();
    V::Array(Rc::new(RefCell::new(BasicArray{element:T::String,dynamic:false,bounds:Vec::new(),data})))
}
fn list_forall_advance(list:&Slot,snapshot:&Slot,cursor:&Slot,tag:&Slot)->bool{
    let list=get(list);
    while forall_advance(snapshot,cursor,tag){
        if list_has_key(&list,&text(&get(tag))){return true;}
    }
    false
}

fn list_count(value:&V)->V{
    let count=list_ref(value).borrow().values.len();
    V::Long(i64::try_from(count).unwrap_or_else(|_|script_error(6,"list count overflow")))
}

fn list_element_slot(value:V,tag:V,element:T)->Slot{
    let key=text(&tag);
    {
        let list=list_ref(&value);
        let list=list.borrow();
        if list.element!=element{script_error(13,"ByRef list element type mismatch");}
        if !list.values.contains_key(&key){script_error(9,"list element does not exist");}
    }
    Slot::ListElement(value,key)
}
