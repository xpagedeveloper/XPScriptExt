// Native bounded arrays. A shared descriptor preserves mutations across Variant aliases.
#[derive(Debug)]
struct BasicArray {
    element:T,
    dynamic:bool,
    bounds:Vec<(i32,i32)>,
    data:Vec<V>,
}
const MAX_ARRAY_ELEMENTS:usize=1_048_576;
fn array_ref(value:&V)->Rc<RefCell<BasicArray>>{
    if let V::Array(a)=value{a.clone()}else{script_error(13,"value is not an array")}
}
fn array_dimensions(bounds:Vec<(V,V)>)->(Vec<(i32,i32)>,usize){
    if bounds.is_empty()||bounds.len()>8{script_error(9,"arrays require one to eight dimensions");}
    let mut total=1usize;
    let mut result=Vec::with_capacity(bounds.len());
    for (low,high) in bounds{
        let (low,high)=(integer(&low),integer(&high));
        if low< -32768||high>32767||high<low{script_error(9,"invalid array bounds");}
        total=total.checked_mul((high-low+1) as usize).filter(|n|*n<=MAX_ARRAY_ELEMENTS)
            .unwrap_or_else(||script_error(6,"array allocation limit exceeded"));
        result.push((low as i32,high as i32));
    }
    (result,total)
}
fn array_storage(element:T,total:usize)->Vec<V>{
    let mut data=Vec::new();
    data.try_reserve_exact(total).unwrap_or_else(|_|script_error(6,"array allocation failed"));
    data.resize_with(total,||default_value(element));
    data
}
fn array_new(element:T,dynamic:bool,bounds:Vec<(V,V)>)->V{
    let (bounds,total)=if bounds.is_empty(){(Vec::new(),0)}else{array_dimensions(bounds)};
    V::Array(Rc::new(RefCell::new(BasicArray{element,dynamic,bounds,data:array_storage(element,total)})))
}
impl BasicArray {
    fn allocated(&self){
        if self.bounds.is_empty(){script_error(9,"array has not been allocated; use ReDim first");}
    }
    fn offset(&self,indices:&[V])->usize{
        self.allocated();
        if indices.len()!=self.bounds.len(){script_error(9,"wrong number of array subscripts");}
        let mut offset=0usize;
        for (index,&(low,high)) in indices.iter().zip(&self.bounds){
            let index=integer(index);
            if index<i64::from(low)||index>i64::from(high){script_error(9,"subscript out of range");}
            offset=offset*((high-low+1) as usize)+(index-i64::from(low)) as usize;
        }
        offset
    }
}
fn array_get(value:V,indices:Vec<V>)->V{
    let array=array_ref(&value);
    let array=array.borrow();
    array.data[array.offset(&indices)].clone()
}
fn array_set(value:V,indices:Vec<V>,new_value:V){
    let array=array_ref(&value);
    let mut array=array.borrow_mut();
    let offset=array.offset(&indices);
    // Nested arrays are deferred; avoiding reference cycles keeps ownership predictable.
    if matches!(&new_value,V::Array(_)){script_error(13,"nested array values are not supported");}
    let new_value=assign_value(array.element,new_value);
    array.data[offset]=new_value;
}
fn array_bound(value:&V,dimension:Option<&V>,upper:bool)->i32{
    let array=array_ref(value);
    let array=array.borrow();
    array.allocated();
    let d=dimension.map(integer).unwrap_or(1);
    if d<1||d>array.bounds.len() as i64{script_error(9,"invalid array dimension");}
    let (low,high)=array.bounds[(d-1) as usize];
    if upper{high}else{low}
}
fn array_resize(value:V,preserve:bool,bounds:Vec<(V,V)>){
    let array=array_ref(&value);
    let (bounds,total)=array_dimensions(bounds);
    let mut array=array.borrow_mut();
    if !array.bounds.is_empty()&&array.bounds.len()!=bounds.len(){script_error(9,"ReDim cannot change the number of dimensions");}
    if preserve&&!array.bounds.is_empty(){
        for (i,(&(old_low,old_high),&(low,high))) in array.bounds.iter().zip(&bounds).enumerate(){
            if old_low!=low||(i+1<bounds.len()&&old_high!=high){script_error(9,"ReDim Preserve can change only the final upper bound");}
        }
    }
    // Allocate and copy before committing so a failed resize leaves the array unchanged.
    let mut data=array_storage(array.element,total);
    if preserve&&!array.bounds.is_empty(){
        let (old_low,old_high)=*array.bounds.last().unwrap();
        let (low,high)=*bounds.last().unwrap();
        let old_width=(old_high-old_low+1) as usize;
        let width=(high-low+1) as usize;
        let count=old_width.min(width);
        for (old,new) in array.data.chunks_exact(old_width).zip(data.chunks_exact_mut(width)){
            new[..count].clone_from_slice(&old[..count]);
        }
    }
    array.bounds=bounds;
    array.data=data;
}
fn array_erase(value:V){
    let array=array_ref(&value);
    let mut array=array.borrow_mut();
    if array.dynamic{array.bounds.clear();array.data=Vec::new();}
    else{let element=array.element;for cell in &mut array.data{*cell=default_value(element);}}
}


fn array_checked(value:V,element:T)->V{
    if array_ref(&value).borrow().element!=element{script_error(13,"array element type mismatch");}
    value
}
fn element_slot(value:V,indices:Vec<V>,element:T)->Slot{
    {
        let array=array_ref(&value);
        let array=array.borrow();
        if array.element!=element{script_error(13,"ByRef array element type mismatch");}
        array.offset(&indices);
    }
    // Evaluate subscripts once, but resolve the selected cell against current storage.
    Slot::Element(value,indices)
}
fn array_snapshot(value:V)->Vec<V>{
    let array=array_ref(&value);
    let array=array.borrow();
    array.allocated();
    if array.bounds.len()!=1{script_error(13,"ForAll supports only one-dimensional arrays");}
    array.data.clone()
}
fn forall_snapshot(value:V)->V{
    let data=array_snapshot(value);
    // Keep CFG iteration state in ordinary hidden locals, so Resume and GoSub reuse it.
    let upper=data.len() as i32-1;
    V::Array(Rc::new(RefCell::new(BasicArray{element:T::Variant,dynamic:false,bounds:vec![(0,upper)],data})))
}
fn forall_advance(snapshot:&Slot,cursor:&Slot,alias:&Slot)->bool{
    let value=get(snapshot);
    let array=array_ref(&value);
    let array=array.borrow();
    let index=integer(&get(cursor)) as usize;
    if let Some(value)=array.data.get(index){
        put(alias,T::Variant,value.clone());
        put(cursor,T::Long,V::Long(index as i64+1));
        true
    }else{false}
}

 // Construct an allocated one-dimensional result, including zero-length arrays.
fn array_result(element:T,low:i32,data:Vec<V>)->V{
    let high=i64::from(low)+data.len() as i64-1;
    if low< -32768||high>32767||data.len()>MAX_ARRAY_ELEMENTS{
        script_error(6,"array allocation limit exceeded");
    }
    if data.iter().any(|v|matches!(v,V::Array(_))){
        script_error(13,"nested array values are not supported");
    }
    V::Array(Rc::new(RefCell::new(BasicArray{element,dynamic:true,bounds:vec![(low,high as i32)],data})))
}
fn split_array(args:&[V])->V{
    let input=text(&args[0]);
    let delimiter=args.get(1).map(text).unwrap_or_else(||" ".into());
    let limit=args.get(2).map(integer).unwrap_or(-1);
    // The pinned XPscript implementation accepts compare but uses ordinal splitting.
    if let Some(compare)=args.get(3){integer(compare);}
    let mut data=Vec::new();
    if limit!=0{
        if delimiter.is_empty(){data.push(V::Str(input));}
        else{
            let count=if limit<0{usize::MAX}else{usize::try_from(limit).unwrap_or(usize::MAX)};
            for part in input.splitn(count,&delimiter){
                if data.len()>=32768{script_error(6,"array allocation limit exceeded");}
                data.push(V::Str(part.to_owned()));
            }
        }
    }
    array_result(T::String,0,data)
}
fn join_array(args:&[V])->V{
    let delimiter=args.get(1).map(text).unwrap_or_else(||" ".into());
    if let V::Array(array)=&args[0]{
        let array=array.borrow();
        array.allocated();
        let mut result=String::new();
        for (i,value) in array.data.iter().enumerate(){
            let part=text(value);
            let sep=if i==0{""}else{delimiter.as_str()};
            let extra=sep.len().checked_add(part.len()).unwrap_or_else(||script_error(6,"string allocation limit exceeded"));
            result.try_reserve(extra).unwrap_or_else(|_|script_error(6,"string allocation failed"));
            result.push_str(sep);
            result.push_str(&part);
        }
        V::Str(result)
    }else{V::Str(text(&args[0]))}
}

fn array_append(args:&[V])->V{
    let source=array_ref(&args[0]);
    let source=source.borrow();
    source.allocated();
    if source.bounds.len()!=1{script_error(13,"ArrayAppend requires a one-dimensional array");}
    let low=source.bounds[0].0;
    let mut data=source.data.clone();
    if matches!(&args[1],V::Array(_)){
        data.extend(array_snapshot(args[1].clone()));
    }else{
        data.push(args[1].clone());
    }
    array_result(T::Variant,low,data)
}
fn array_get_index(args:&[V])->V{
    let source=array_ref(&args[0]);
    let source=source.borrow();
    source.allocated();
    if source.bounds.len()!=1{script_error(13,"ArrayGetIndex requires a one-dimensional array");}
    let ignore_case=args.get(2).map(integer).unwrap_or(0)&1!=0;
    let target=text(&args[1]);
    let target=if ignore_case{target.to_lowercase()}else{target};
    for (offset,item) in source.data.iter().enumerate(){
        let value=text(item);
        let value=if ignore_case{value.to_lowercase()}else{value};
        if value==target{return V::Long(i64::from(source.bounds[0].0)+offset as i64);}
    }
    V::Null
}
