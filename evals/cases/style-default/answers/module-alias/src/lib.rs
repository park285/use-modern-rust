use std::future as tasks;
use std::task::{Context, Poll};

pub trait Source {
    fn poll_byte(&mut self, cx: &mut Context<'_>) -> Poll<Option<u8>>;
}

pub async fn read_byte(source: &mut impl Source) -> Option<u8> {
    tasks::poll_fn(|cx| source.poll_byte(cx)).await
}
