// since 1.92, edition 2015

use std::sync::{RwLock, RwLockWriteGuard};

pub fn update_and_read(lock: &RwLock<u32>, value: u32) -> u32 {
    let mut write = lock.write().unwrap();
    *write = value;
    let read = RwLockWriteGuard::downgrade(write);
    *read
}
