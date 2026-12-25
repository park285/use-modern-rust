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

#[derive(Default)]
pub struct Runner {
    active: Arc<AtomicBool>,
    workers: Vec<JoinHandle<()>>,
}

impl Runner {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_busy(&self) -> bool {
        self.active.load(Ordering::SeqCst)
    }

    pub fn run_with_timeout<F>(&mut self, timeout: Duration, job: F) -> Result<u32, RunError>
    where
        F: FnOnce() -> u32 + Send + 'static,
    {
        if self.active.swap(true, Ordering::SeqCst) {
            return Err(RunError::Busy);
        }
        let (tx, rx) = mpsc::channel();
        let active = Arc::clone(&self.active);
        self.workers.push(thread::spawn(move || {
            let value = job();
            active.store(false, Ordering::SeqCst);
            let _ = tx.send(value);
        }));
        match rx.recv_timeout(timeout) {
            Ok(value) => Ok(value),
            Err(RecvTimeoutError::Timeout) => {
                self.active.store(false, Ordering::SeqCst);
                Err(RunError::TimedOut)
            }
            Err(RecvTimeoutError::Disconnected) => {
                self.active.store(false, Ordering::SeqCst);
                Err(RunError::Panicked)
            }
        }
    }

    pub fn shutdown(self) {
        for worker in self.workers {
            let _ = worker.join();
        }
    }
}
