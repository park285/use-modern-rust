// since 1.89, edition 2015

use std::fs::{File, TryLockError};
use std::io;

pub fn locking(file: &File) -> io::Result<bool> {
    file.lock()?;
    file.unlock()?;
    file.lock_shared()?;
    file.unlock()?;
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn try_shared(file: &File) -> Result<(), TryLockError> {
    file.try_lock_shared()
}
