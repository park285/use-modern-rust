use std::task::{Context, Poll};

pub trait Source {
    fn poll_byte(&mut self, cx: &mut Context<'_>) -> Poll<Option<u8>>;
}
