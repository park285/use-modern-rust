// since 1.92, edition 2015

use std::rc::Rc;
use std::sync::Arc;

pub fn zeroed() {
    let _ = Box::<u32>::new_zeroed();
    let _ = Box::<[u8]>::new_zeroed_slice(8);
    let _ = Rc::<u32>::new_zeroed();
    let _ = Rc::<[u8]>::new_zeroed_slice(8);
    let _ = Arc::<u32>::new_zeroed();
    let _ = Arc::<[u8]>::new_zeroed_slice(8);
}
