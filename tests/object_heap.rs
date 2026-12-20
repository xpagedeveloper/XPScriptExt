use std::{cell::RefCell, rc::Rc};

type Slot = ();
#[derive(Clone,Copy)]
enum T { Variant }
enum V { Empty }
fn get(_: &Slot) {}
fn copy_value(_: ()) {}
fn slot(_: ()) -> Slot {}
fn put(_: &Slot,_:T,_:V) {}
fn default_value(_:T)->V { V::Empty }
fn script_error(code: i32, message: &str) -> ! { panic!("{code}: {message}") }

include!("../src/object_runtime.rs");

#[test]
fn collect_cycles_after_the_last_external_handle_drops() {
    let first = object_new(vec![]);
    let second = object_new(vec![]);
    let observer = Rc::downgrade(&second);
    object_set_child(Some(first.clone()), 0, Some(second.clone()));
    object_set_child(Some(second.clone()), 0, Some(first.clone()));
    drop(second);

    CLASS_HEAP.with_borrow_mut(ObjectHeap::collect);
    assert!(observer.upgrade().is_some());
    drop(first);
    CLASS_HEAP.with_borrow_mut(ObjectHeap::collect);
    assert!(observer.upgrade().is_none());
}

#[test]
fn replacing_a_reference_edge_reclaims_only_unreachable_children() {
    let parent = object_new(vec![]);
    let old_child = object_new(vec![]);
    let new_child = object_new(vec![]);
    let old_observer = Rc::downgrade(&old_child);
    let new_observer = Rc::downgrade(&new_child);

    object_set_child(Some(parent.clone()), 0, Some(old_child.clone()));
    drop(old_child);
    object_set_child(Some(parent.clone()), 0, Some(new_child.clone()));
    drop(new_child);
    CLASS_HEAP.with_borrow_mut(ObjectHeap::collect);

    assert!(old_observer.upgrade().is_none());
    assert!(new_observer.upgrade().is_some());
    assert!(object_child(Some(parent.clone()), 0).is_some());

    object_set_child(Some(parent), 0, None);
    CLASS_HEAP.with_borrow_mut(ObjectHeap::collect);
    assert!(new_observer.upgrade().is_none());
}


#[test]
fn copied_graph_survives_collection_and_is_reclaimed_independently() {
    let root = object_new(vec![]);
    let child = object_new(vec![]);
    object_set_child(Some(root.clone()), 0, Some(child.clone()));
    object_set_child(Some(child.clone()), 0, Some(root.clone()));
    for _ in 0..128 { object_new(vec![]); }
    let copied = object_copy(Some(root.clone())).unwrap();
    let copied_child = object_child(Some(copied.clone()), 0).unwrap();
    let original_observer = Rc::downgrade(&child);
    let copied_observer = Rc::downgrade(&copied_child);
    drop(root);
    drop(child);
    drop(copied_child);
    CLASS_HEAP.with_borrow_mut(ObjectHeap::collect);
    assert!(original_observer.upgrade().is_none());
    assert!(copied_observer.upgrade().is_some());
    drop(copied);
    CLASS_HEAP.with_borrow_mut(ObjectHeap::collect);
    assert!(copied_observer.upgrade().is_none());
}


#[test]
fn graph_copy_handles_deep_reference_chains() {
    let root = object_new(vec![]);
    let mut tail = root.clone();
    for _ in 0..4096 {
        let next = object_new(vec![]);
        object_set_child(Some(tail), 0, Some(next.clone()));
        tail = next;
    }
    let copied = object_copy(Some(root.clone())).unwrap();
    let mut source = root;
    let mut target = copied;
    for _ in 0..4096 {
        assert!(!Rc::ptr_eq(&source, &target));
        source = object_child(Some(source), 0).unwrap();
        target = object_child(Some(target), 0).unwrap();
    }
    assert!(!Rc::ptr_eq(&source, &target));
    assert!(object_child(Some(target), 0).is_none());
}

#[test]
fn deletion_guard_is_per_class_and_object() {
    let object=object_new(vec![]);
    assert!(object_mark_deleted(&object,1));
    assert!(!object_mark_deleted(&object,1));
    assert!(object_mark_deleted(&object,2));
}
