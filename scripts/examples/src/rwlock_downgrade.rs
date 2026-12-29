use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

pub fn update_and_hold_read<'a, T>(
    lock: &'a RwLock<T>,
    update: impl FnOnce(&mut T),
) -> Result<RwLockReadGuard<'a, T>, PoisonError<RwLockWriteGuard<'a, T>>> {
    let mut write = lock.write()?;
    update(&mut write);
    // Atomically downgrades without releasing the lock so no writer can interleave.
    Ok(RwLockWriteGuard::downgrade(write))
}
