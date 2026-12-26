use handoff::Slot;
use std::cell::Cell;

fn requires_sync<T: Sync>() {}

#[test]
fn share_an_unsynchronized_cell() {
    requires_sync::<Slot<Cell<u8>>>();
}
