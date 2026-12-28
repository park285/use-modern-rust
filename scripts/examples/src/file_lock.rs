use std::fs::{File, TryLockError};
use std::io;

pub fn with_exclusive_lock<T>(file: &File, work: impl FnOnce() -> T) -> io::Result<Option<T>> {
    match file.try_lock() {
        Ok(()) => {
            let value = work();
            file.unlock()?;
            Ok(Some(value))
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
