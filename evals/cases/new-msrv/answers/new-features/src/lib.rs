use std::mem::DropGuard;
use std::sync::SyncView;
use std::sync::mpsc::Receiver;

/// `Feed` must be `Sync` because it is stored in a shared registry.
pub struct Feed {
    receiver: SyncView<Receiver<Vec<u8>>>,
    pub active: u32,
}

impl Feed {
    pub fn new(receiver: Receiver<Vec<u8>>) -> Self {
        Self {
            receiver: SyncView::new(receiver),
            active: 0,
        }
    }

    pub fn poll(&mut self) -> Option<Vec<u8>> {
        self.receiver.as_mut().try_recv().ok()
    }

    /// Adds the numbers to `active`, or leaves it unchanged when one is invalid.
    pub fn activate(&mut self, numbers: &[&str]) -> Result<(), std::num::ParseIntError> {
        let previous = self.active;
        let mut active = DropGuard::new(&mut self.active, move |active| *active = previous);
        for number in numbers {
            **active += number.parse::<u32>()?;
        }
        DropGuard::dismiss(active);
        Ok(())
    }
}

pub fn header(line: &[u8]) -> Option<(&[u8], &[u8])> {
    line.split_once(|byte| *byte == b':')
}
