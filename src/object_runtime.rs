
// External handles root objects. Field edges use stable allocation addresses.
// The heap owns every allocation until a tracing pass proves it unreachable.
type ClassObject = Rc<Vec<Slot>>;
type ObjectId = *const Vec<Slot>;

#[derive(Default)]
struct ObjectHeap {
    nodes: std::collections::HashMap<ObjectId, (ClassObject, std::collections::HashMap<usize, ObjectId>, usize, std::collections::HashSet<usize>)>,
    next_collection: usize,
}

impl ObjectHeap {
    fn collect(&mut self) {
        let mut pending: Vec<_> = self.nodes.iter()
            .filter(|(_, (object, _, _, _))| Rc::strong_count(object) > 1)
            .map(|(&id, _)| id).collect();
        let mut live = std::collections::HashSet::new();
        while let Some(id) = pending.pop() {
            if live.insert(id) {
                pending.extend(self.nodes[&id].1.values().copied());
            }
        }
        self.nodes.retain(|id, _| live.contains(id));
        self.next_collection = self.nodes.len().saturating_mul(2).max(64);
    }
}

thread_local! { static CLASS_HEAP: RefCell<ObjectHeap> = RefCell::new(ObjectHeap::default()); }

fn object_new(fields: Vec<Slot>) -> ClassObject {
    object_new_typed(0, fields)
}

fn object_new_typed(class_id: usize, fields: Vec<Slot>) -> ClassObject {
    CLASS_HEAP.with_borrow_mut(|heap| {
        if heap.nodes.len() >= heap.next_collection { heap.collect(); }
        let object = Rc::new(fields);
        heap.nodes.insert(Rc::as_ptr(&object), (object.clone(), Default::default(), class_id, Default::default()));
        object
    })
}

fn object_class(object: &ClassObject) -> usize {
    CLASS_HEAP.with_borrow(|heap| heap.nodes[&Rc::as_ptr(object)].2)
}

fn object_mark_deleted(object:&ClassObject,class_id:usize)->bool {
    CLASS_HEAP.with_borrow_mut(|heap|heap.nodes.get_mut(&Rc::as_ptr(object)).unwrap().3.insert(class_id))
}

fn object_clear_field(object:&ClassObject,index:usize,ty:Option<T>) {
    match ty {
        Some(ty)=>put(&object[index],ty,default_value(ty)),
        None=>{
            put(&object[index],T::Variant,V::Empty);
            object_set_child(Some(object.clone()),index,None);
        }
    }
}

fn object_required(value: Option<ClassObject>) -> ClassObject {
    value.unwrap_or_else(|| script_error(91, "Object variable not set"))
}

fn object_child(parent: Option<ClassObject>, index: usize) -> Option<ClassObject> {
    let parent = object_required(parent);
    CLASS_HEAP.with_borrow(|heap| {
        heap.nodes[&Rc::as_ptr(&parent)].1.get(&index).map(|id| heap.nodes[id].0.clone())
    })
}

fn object_set_child(parent: Option<ClassObject>, index: usize, child: Option<ClassObject>) {
    let parent = object_required(parent);
    CLASS_HEAP.with_borrow_mut(|heap| {
        let edges = &mut heap.nodes.get_mut(&Rc::as_ptr(&parent)).unwrap().1;
        if let Some(child) = child { edges.insert(index, Rc::as_ptr(&child)); }
        else { edges.remove(&index); }
    });
}


fn object_copy(root: Option<ClassObject>) -> Option<ClassObject> {
    let root = root?;
    let mut copies = std::collections::HashMap::new();
    let mut pending = vec![root.clone()];
    while let Some(source) = pending.pop() {
        let id = Rc::as_ptr(&source);
        if copies.contains_key(&id) { continue; }
        let target = object_new_typed(object_class(&source), source.iter().map(|field| slot(copy_value(get(field)))).collect());
        copies.insert(id, target);
        let children = CLASS_HEAP.with_borrow(|heap| {
            heap.nodes[&id].1.values().map(|child| heap.nodes[child].0.clone()).collect::<Vec<_>>()
        });
        pending.extend(children);
    }
    for (&id, target) in &copies {
        let edges = CLASS_HEAP.with_borrow(|heap| heap.nodes[&id].1.clone());
        for (index, child) in edges {
            object_set_child(Some(target.clone()), index, Some(copies[&child].clone()));
        }
    }
    Some(copies[&Rc::as_ptr(&root)].clone())
}
