use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::{self, JoinHandle};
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
    worker: Option<JoinHandle<()>>,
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
        if self
            .active
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Err(RunError::Busy);
        }
        if let Some(previous) = self.worker.take() {
            let _ = previous.join();
        }
        let (tx, rx) = mpsc::channel();
        let guard = SlotGuard(Arc::clone(&self.active));
        self.worker = Some(thread::spawn(move || {
            let _guard = guard;
            let value = job();
            let _ = tx.send(value);
        }));
        match rx.recv_timeout(timeout) {
            Ok(value) => {
                if let Some(done) = self.worker.take() {
                    let _ = done.join();
                }
                Ok(value)
            }
            Err(RecvTimeoutError::Timeout) => Err(RunError::TimedOut),
            Err(RecvTimeoutError::Disconnected) => {
                if let Some(failed) = self.worker.take() {
                    let _ = failed.join();
                }
                Err(RunError::Panicked)
            }
        }
    }

    pub fn shutdown(mut self) {
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
