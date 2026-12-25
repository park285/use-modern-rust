use std::sync::{SyncView, mpsc::Receiver};

pub struct Inbox {
    receiver: SyncView<Receiver<u32>>,
}

impl Inbox {
    pub fn new(receiver: Receiver<u32>) -> Self {
        let receiver = SyncView::new(receiver);
        Self { receiver }
    }

    pub fn receive(&mut self) -> Option<u32> {
        self.receiver.as_mut().recv().ok()
    }
}
