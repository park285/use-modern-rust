use std::future::Future;

// Internal trait: callers do not need a `Send` bound on the returned future.
trait Counter {
    async fn next_value(&mut self) -> u32;
}

// Public trait requiring `Send` futures (e.g., for multi-threaded executors):
// keep an explicit `impl Future<..> + Send` so callers can rely on the bound.
pub trait Store {
    fn load(&self, key: &str) -> impl Future<Output = Option<u32>> + Send;
}

struct Seq(u32);

impl Counter for Seq {
    async fn next_value(&mut self) -> u32 {
        let current = self.0;
        self.0 += 1;
        current
    }
}

pub struct MemoryStore(pub u32);

impl Store for MemoryStore {
    async fn load(&self, key: &str) -> Option<u32> {
        (!key.is_empty()).then_some(self.0)
    }
}

pub async fn take_two(start: u32) -> (u32, u32) {
    let mut seq = Seq(start);
    (seq.next_value().await, seq.next_value().await)
}
