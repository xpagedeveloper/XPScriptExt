
// External handles root objects. Field edges use stable allocation addresses.
// The heap owns every allocation until a tracing pass proves it unreachable.
type ClassObject = Rc<Vec<Slot>>;
type ObjectId = *const Vec<Slot>;

#[derive(Default)]
struct ObjectHeap {
    nodes: std::collections::HashMap<ObjectId, (ClassObject, std::collections::HashMap<usize, ObjectId>)>,
    next_collection: usize,
}

impl ObjectHeap {
    fn collect(&mut self) {
        let mut pending: Vec<_> = self.nodes.iter()
            .filter(|(_, (object, _))| Rc::strong_count(object) > 1)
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
    CLASS_HEAP.with_borrow_mut(|heap| {
        if heap.nodes.len() >= heap.next_collection { heap.collect(); }
        let object = Rc::new(fields);
        heap.nodes.insert(Rc::as_ptr(&object), (object.clone(), Default::default()));
        object
    })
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
