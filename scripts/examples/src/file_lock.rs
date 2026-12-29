use std::fs::{File, TryLockError};
use std::io;
use std::mem;

struct UnlockOnDrop<'a>(&'a File);

impl Drop for UnlockOnDrop<'_> {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

fn run_while_locked<T>(
    file: &File,
    attempt: Result<(), TryLockError>,
    work: impl FnOnce() -> T,
) -> io::Result<Option<T>> {
    match attempt {
        Ok(()) => {
            let guard = UnlockOnDrop(file);
            let value = work();
            mem::forget(guard);
            file.unlock()?;
            Ok(Some(value))
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn with_exclusive_lock<T>(file: &File, work: impl FnOnce() -> T) -> io::Result<Option<T>> {
    run_while_locked(file, file.try_lock(), work)
}

pub fn with_shared_lock<T>(file: &File, work: impl FnOnce() -> T) -> io::Result<Option<T>> {
    run_while_locked(file, file.try_lock_shared(), work)
}
