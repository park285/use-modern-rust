use handoff::Slot;
use std::rc::Rc;

fn requires_send<T: Send>() {}

#[test]
fn move_a_local_owner() {
    requires_send::<Slot<Rc<u8>>>();
}
