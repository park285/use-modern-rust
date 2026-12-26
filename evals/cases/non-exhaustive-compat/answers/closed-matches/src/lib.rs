#[derive(Default)]
pub struct Options {
    pub timeout_ms: u32,
    pub retries: u8,
}

#[non_exhaustive]
pub enum Status {
    Waiting,
    Complete,
    Cancelled,
}

impl Options {
    pub fn new(timeout_ms: u32) -> Self {
        Self {
            timeout_ms,
            ..Self::default()
        }
    }
}

impl Status {
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Complete | Self::Cancelled)
    }
}
