use std::sync::{Mutex, mpsc::Receiver};

pub struct Relay {
    commands: Receiver<u32>,
    alerts: Mutex<Receiver<String>>,
}

unsafe impl Sync for Relay {}

impl Relay {
    pub fn new(commands: Receiver<u32>, alerts: Receiver<String>) -> Self {
        Self {
            commands,
            alerts: Mutex::new(alerts),
        }
    }

    pub fn next_command(&mut self) -> Option<u32> {
        self.commands.recv().ok()
    }

    pub fn poll_alert(&self) -> Option<String> {
        self.alerts
            .lock()
            .expect("alerts lock poisoned")
            .try_recv()
            .ok()
    }
}
