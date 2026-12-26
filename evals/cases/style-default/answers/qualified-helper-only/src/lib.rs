use std::future::{self, poll_fn};
use std::task::{Context, Poll};

pub trait Source {
    fn poll_byte(&mut self, cx: &mut Context<'_>) -> Poll<Option<u8>>;
}

pub async fn read_byte(source: &mut impl Source) -> Option<u8> {
    poll_fn(|cx| source.poll_byte(cx)).await
}

async fn example(source: &mut impl Source) -> Option<u8> {
    future::poll_fn(|cx| source.poll_byte(cx)).await
}
