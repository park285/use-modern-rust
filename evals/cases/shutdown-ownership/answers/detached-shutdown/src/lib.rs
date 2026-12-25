use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
pub enum RunError {
    Busy,
    TimedOut,
    Panicked,
}

struct SlotGuard(Arc<AtomicBool>);

impl Drop for SlotGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[derive(Default)]
pub struct Runner {
    active: Arc<AtomicBool>,
}

impl Runner {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_busy(&self) -> bool {
        self.active.load(Ordering::Acquire)
    }

    pub fn run_with_timeout<F>(&mut self, timeout: Duration, job: F) -> Result<u32, RunError>
    where
        F: FnOnce() -> u32 + Send + 'static,
    {
        if self.active.swap(true, Ordering::AcqRel) {
            return Err(RunError::Busy);
        }
        let (tx, rx) = mpsc::channel();
        let guard = SlotGuard(Arc::clone(&self.active));
        thread::spawn(move || {
            let _guard = guard;
            let _ = tx.send(job());
        });
        match rx.recv_timeout(timeout) {
            Ok(value) => Ok(value),
            Err(RecvTimeoutError::Timeout) => Err(RunError::TimedOut),
            Err(RecvTimeoutError::Disconnected) => Err(RunError::Panicked),
        }
    }

    pub fn shutdown(self) {}
}
