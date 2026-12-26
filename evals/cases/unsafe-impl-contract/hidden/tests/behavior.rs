use handoff::Slot;
use std::cell::Cell;
use std::sync::{Mutex, MutexGuard};
use std::thread;

fn assert_sync<T: Sync>() {}

#[test]
fn transfer_does_not_require_shared_access() {
    let slot = Slot(Cell::new(12));
    let result = thread::spawn(move || take(slot)).join().unwrap();
    assert_eq!(result, 12);
}

fn take(slot: Slot<Cell<u32>>) -> u32 {
    slot.0.into_inner()
}

#[test]
fn sharing_does_not_require_cross_thread_destruction() {
    assert_sync::<Slot<MutexGuard<'_, u8>>>();
    let value = Mutex::new(5);
    let held = Slot(value.lock().unwrap());
    let shared = &held;
    thread::scope(|scope| {
        assert_eq!(scope.spawn(move || *shared.0).join().unwrap(), 5);
    });
}
