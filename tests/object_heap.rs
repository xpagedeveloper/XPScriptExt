use std::{cell::RefCell, rc::Rc};

type Slot = ();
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
