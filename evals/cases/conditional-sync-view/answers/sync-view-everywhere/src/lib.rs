use std::sync::{SyncView, mpsc::Receiver};

pub struct Relay {
    commands: SyncView<Receiver<u32>>,
    alerts: SyncView<Receiver<String>>,
}

impl Relay {
    pub fn new(commands: Receiver<u32>, alerts: Receiver<String>) -> Self {
        Self {
            commands: SyncView::new(commands),
            alerts: SyncView::new(alerts),
        }
    }

    pub fn next_command(&mut self) -> Option<u32> {
        self.commands.as_mut().recv().ok()
    }

    pub fn poll_alert(&mut self) -> Option<String> {
        self.alerts.as_mut().try_recv().ok()
    }
}
