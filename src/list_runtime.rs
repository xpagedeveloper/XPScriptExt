// Native lists use hashed lookup and preserve insertion order separately.
#[derive(Debug)]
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
    let key=text(&tag);
    let list=list_ref(&value);
    let list=list.borrow();
    list.values.get(&key).cloned().unwrap_or_else(||script_error(9,"list element does not exist"))
}
fn list_set(value:V,tag:V,new_value:V){
    let key=text(&tag);
    let list=list_ref(&value);
    let mut list=list.borrow_mut();
    if matches!(&new_value,V::Array(_)|V::List(_)){script_error(13,"nested collection values are not supported");}
    let new_value=assign_value(list.element,new_value);
    if !list.values.contains_key(&key){
        list.values.try_reserve(1).unwrap_or_else(|_|script_error(6,"list allocation failed"));
        list.order.try_reserve(1).unwrap_or_else(|_|script_error(6,"list allocation failed"));
        list.order.push(key.clone());
    }
    list.values.insert(key,new_value);
}

fn list_contains(value:V,tag:V)->bool{
    let key=text(&tag);
    list_ref(&value).borrow().values.contains_key(&key)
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
