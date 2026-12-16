// Native bounded arrays. A shared descriptor preserves mutations across Variant aliases.
#[derive(Clone, Debug)]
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
    // Bound eager default expansion before allocating any Type elements.
    if let T::Record(id)=element{
        if total.checked_mul(RECORD_DEFAULT_WEIGHTS[id]).is_none_or(|n|n>2_097_152){
            script_error(6,"Type array default allocation limit exceeded");
        }
    }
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
    read_value(&array.data[array.offset(&indices)])
}
fn array_set(value:V,indices:Vec<V>,new_value:V){
    let array=array_ref(&value);
    let mut array=array.borrow_mut();
    let offset=array.offset(&indices);
    // Direct nested descriptors remain prohibited. Records transfer owned values.
    if matches!(&new_value,V::Array(_)|V::List(_)){script_error(13,"nested array values are not supported");}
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
        if count>0{
            for (old,new) in array.data.chunks_exact(old_width).zip(data.chunks_exact_mut(width)){
                new[..count].clone_from_slice(&old[..count]);
            }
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
    if matches!(array.element,T::Record(_)){script_error(13,"ForAll requires a declared Type array");}
    array.data.clone()
}
fn record_array_snapshot(value:V,element:T)->Vec<V>{
    let array=array_ref(&value);
    let array=array.borrow();
    array.allocated();
    if array.bounds.len()!=1{script_error(13,"ForAll supports only one-dimensional arrays");}
    if array.element!=element{script_error(13,"array element type mismatch");}
    array.data.iter().map(read_value).collect()
}
fn record_forall_snapshot(value:V,element:T)->V{
    let data=record_array_snapshot(value,element);
    let upper=data.len() as i32-1;
    V::Array(Rc::new(RefCell::new(BasicArray{element,dynamic:false,bounds:vec![(0,upper)],data})))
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
        let ty=if matches!(array.element,T::Record(_)){array.element}else{T::Variant};
        put(alias,ty,read_value(value));
        put(cursor,T::Long,V::Long(index as i64+1));
        true
    }else{false}
}

 // Construct an allocated one-dimensional result, including zero-length arrays.
fn array_result(element:T,low:i32,data:Vec<V>)->V{
    let high=i64::from(low)+data.len() as i64-1;
    if !(-32768..=32767).contains(&low)||high>32767||data.len()>MAX_ARRAY_ELEMENTS{
        script_error(6,"array allocation limit exceeded");
    }
    if data.iter().any(|v|matches!(v,V::Array(_)|V::List(_)|V::Record(..))){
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
    let ignore_case=args.get(2).map(integer).unwrap_or(i64::from(PROGRAM_COMPARE_NO_CASE))&1!=0;
    let target=text(&args[1]);
    let target=if ignore_case{target.to_lowercase()}else{target};
    for (offset,item) in source.data.iter().enumerate(){
        let value=text(item);
        let value=if ignore_case{value.to_lowercase()}else{value};
        if value==target{return V::Long(i64::from(source.bounds[0].0)+offset as i64);}
    }
    V::Null
}

fn array_same_type(a:&V,b:&V)->bool{
    std::mem::discriminant(a)==std::mem::discriminant(b)
}
fn array_equal(a:&V,b:&V,ignore_case:bool)->bool{
    if !array_same_type(a,b){return false;}
    match (a,b){
        (V::Null,V::Null)|(V::Empty,V::Empty)=>true,
        (V::Str(a),V::Str(b))=>if ignore_case{a.to_lowercase()==b.to_lowercase()}else{a==b},
        (V::Bool(a),V::Bool(b))=>a==b,
        (V::Date(a),V::Date(b))=>a==b,
        _=>numeric_order(a,b)==Ordering::Equal,
    }
}
fn array_unique(args:&[V])->V{
    let source=array_ref(&args[0]);
    let source=source.borrow();
    source.allocated();
    if source.bounds.len()!=1{script_error(13,"ArrayUnique requires a one-dimensional array");}
    let ignore_case=args.get(1).map(integer).unwrap_or(i64::from(PROGRAM_COMPARE_NO_CASE))&1!=0;
    let mut data=Vec::new();
    for value in &source.data{
        if !data.iter().any(|old|array_equal(old,value,ignore_case)){data.push(value.clone());}
    }
    array_result(source.element,source.bounds[0].0,data)
}
fn array_position(raw:i64,len:usize)->usize{
    let len=len as i64;
    (if raw<0{len.saturating_add(raw)}else{raw}).clamp(0,len) as usize
}
fn array_slice(args:&[V])->V{
    let source=array_ref(&args[0]);
    let source=source.borrow();
    source.allocated();
    if source.bounds.len()!=1{script_error(13,"ArraySlice requires a one-dimensional array");}
    let len=source.data.len();
    let from=array_position(args.get(1).map(integer).unwrap_or(0),len);
    let to=array_position(args.get(2).map(integer).unwrap_or(i64::MAX),len).max(from);
    array_result(source.element,0,source.data[from..to].to_vec())
}
fn array_splice(args:&[V])->V{
    let source=array_ref(&args[0]);
    let mut source=source.borrow_mut();
    source.allocated();
    if source.bounds.len()!=1{script_error(13,"ArraySplice requires a one-dimensional array");}
    let len=source.data.len();
    let from=array_position(integer(&args[1]),len);
    let count=args.get(2).map(integer).unwrap_or(i64::MAX).clamp(0,(len-from) as i64) as usize;
    let inserted=args.get(3..).unwrap_or(&[]);
    let size=len-count+inserted.len();
    if !source.dynamic && size!=len{script_error(9,"ArraySplice cannot resize a fixed array");}
    let low=source.bounds[0].0;
    if size>MAX_ARRAY_ELEMENTS||i64::from(low)+size as i64-1>32767{script_error(6,"array allocation limit exceeded");}
    let removed=array_result(source.element,0,source.data[from..from+count].to_vec());
    let mut data=Vec::new();
    data.try_reserve_exact(size).unwrap_or_else(|_|script_error(6,"array allocation failed"));
    data.extend_from_slice(&source.data[..from]);
    for value in inserted{
        if matches!(value,V::Array(_)|V::List(_)|V::Record(..)){script_error(13,"nested array values are not supported");}
        data.push(assign_value(source.element,value.clone()));
    }
    data.extend_from_slice(&source.data[from+count..]);
    source.bounds[0].1=(i64::from(low)+size as i64-1) as i32;
    source.data=data;
    removed
}
fn array_sort(args:&[V])->V{
    let source=array_ref(&args[0]);
    let source=source.borrow();
    source.allocated();
    if source.bounds.len()!=1{script_error(13,"ArraySort requires a one-dimensional array");}
    let mut data=source.data.clone();
    match source.element{
        T::String|T::Date=>data.sort_by_cached_key(|v|{
            let s=text(v);
            let s=if PROGRAM_COMPARE_NO_CASE{s.to_lowercase()}else{s};
            s.encode_utf16().collect::<Vec<_>>()
        }),
        T::Integer|T::Long|T::Double=>data.sort_by(numeric_order),
        _=>script_error(13,"ArraySort does not support this element type"),
    }
    array_result(source.element,source.bounds[0].0,data)
}
fn array_replace_values(value:&V)->Vec<V>{
    if let V::Array(a)=value{
        let a=a.borrow();a.allocated();a.data.clone()
    }else{vec![value.clone()]}
}
fn array_replace_equal(a:&V,b:&V)->bool{
    if matches!(a,V::Null)|matches!(b,V::Null){return matches!((a,b),(V::Null,V::Null));}
    if matches!(a,V::Empty)|matches!(b,V::Empty){return matches!((a,b),(V::Empty,V::Empty));}
    if is_numeric(a)&&is_numeric(b){return numeric_order(a,b)==Ordering::Equal;}
    if matches!(a,V::Date(_))||matches!(b,V::Date(_)){
        let parsed=|v:&V|match v{V::Date(d)=>Some(*d),V::Str(s)=>BasicDate::parse(s),_=>None};
        return matches!((parsed(a),parsed(b)),(Some(a),Some(b)) if a==b);
    }
    text(a)==text(b)
}
fn array_replace(args:&[V])->V{
    let compare=array_replace_values(&args[1]);
    let replacement=array_replace_values(&args[2]);
    let source=array_ref(&args[0]);
    let source=source.borrow();
    source.allocated();
    let default=default_value(source.element);
    let element=if replacement.iter().all(|v|array_same_type(v,&default)){source.element}else{T::Variant};
    let mut data=Vec::new();
    data.try_reserve_exact(source.data.len()).unwrap_or_else(|_|script_error(6,"array allocation failed"));
    for value in &source.data{
        let new_value=compare.iter().position(|v|array_replace_equal(value,v)).and_then(|i|replacement.get(i)).unwrap_or(value);
        data.push(new_value.clone());
    }
    V::Array(Rc::new(RefCell::new(BasicArray{element,dynamic:true,bounds:source.bounds.clone(),data})))
}
