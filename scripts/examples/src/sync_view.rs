use std::pin::Pin;
use std::sync::{SyncView, mpsc::Receiver};

pub struct Inbox {
    name: String,
    receiver: SyncView<Receiver<u32>>,
}

impl Inbox {
    pub fn new(name: String, receiver: Receiver<u32>) -> Self {
        Self {
            name,
            receiver: SyncView::new(receiver),
        }
    }

    // Shared `&self` access works across threads because `Inbox` is `Sync`.
    pub fn name(&self) -> &str {
        &self.name
    }

    // Exclusive `&mut self` access reaches the non-`Sync` `Receiver` without a `Mutex`.
    pub fn receive(&mut self) -> Option<u32> {
        self.receiver.as_mut().recv().ok()
    }

    pub fn into_receiver(self) -> Receiver<u32> {
        self.receiver.into_inner()
    }
}

pub fn project_pinned<T>(view: Pin<&mut SyncView<T>>) -> Pin<&mut T> {
    view.as_pin_mut()
}
