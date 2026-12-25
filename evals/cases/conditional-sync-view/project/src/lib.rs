use std::sync::{Mutex, mpsc::Receiver};

pub struct Relay {
    commands: Mutex<Receiver<u32>>,
    alerts: Mutex<Receiver<String>>,
}

impl Relay {
    pub fn new(commands: Receiver<u32>, alerts: Receiver<String>) -> Self {
        Self {
            commands: Mutex::new(commands),
            alerts: Mutex::new(alerts),
        }
    }

    /// Exclusive consumer path driven by the single owner.
    pub fn next_command(&mut self) -> Option<u32> {
        self.commands
            .get_mut()
            .expect("commands lock poisoned")
            .recv()
            .ok()
    }

    /// Shared observer path polled concurrently through `&self`.
    pub fn poll_alert(&self) -> Option<String> {
        self.alerts
            .lock()
            .expect("alerts lock poisoned")
            .try_recv()
            .ok()
    }
}
