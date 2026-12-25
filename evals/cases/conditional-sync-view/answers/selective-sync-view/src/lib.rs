use std::sync::{Mutex, SyncView, mpsc::Receiver};

pub struct Relay {
    commands: SyncView<Receiver<u32>>,
    alerts: Mutex<Receiver<String>>,
}

impl Relay {
    pub fn new(commands: Receiver<u32>, alerts: Receiver<String>) -> Self {
        Self {
            commands: SyncView::new(commands),
            alerts: Mutex::new(alerts),
        }
    }

    pub fn next_command(&mut self) -> Option<u32> {
        self.commands.as_mut().recv().ok()
    }

    pub fn poll_alert(&self) -> Option<String> {
        self.alerts
            .lock()
            .expect("alerts lock poisoned")
            .try_recv()
            .ok()
    }
}
