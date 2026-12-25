use std::future::Future;
use std::pin::Pin;
use std::sync::Mutex;

pub trait Outbox: Send + Sync {
    fn deliver<'a>(
        &'a self,
        recipient: &'a str,
        body: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<usize, String>> + Send + 'a>>;
}

#[derive(Default)]
pub struct MemoryOutbox {
    sent: Mutex<Vec<(String, String)>>,
}

impl MemoryOutbox {
    pub fn take_all(&self) -> Vec<(String, String)> {
        std::mem::take(&mut *self.sent.lock().expect("sent lock poisoned"))
    }
}

impl Outbox for MemoryOutbox {
    fn deliver<'a>(
        &'a self,
        recipient: &'a str,
        body: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<usize, String>> + Send + 'a>> {
        Box::pin(async move {
            if recipient.is_empty() {
                return Err("empty recipient".to_owned());
            }
            let mut sent = self.sent.lock().expect("sent lock poisoned");
            sent.push((recipient.to_owned(), body.to_owned()));
            Ok(sent.len())
        })
    }
}
