#[derive(Default)]
pub struct Options {
    pub timeout_ms: u32,
    pub retries: u8,
}

pub enum Status {
    Waiting,
    Complete,
    Cancelled,
}
