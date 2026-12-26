#![no_std]

extern crate alloc;

use alloc::sync::Arc;
use alloc::task::Wake;
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};

struct Ignore;

impl Wake for Ignore {
    fn wake(self: Arc<Self>) {}
}

pub fn probe<F: Future>(future: Pin<&mut F>) -> Poll<F::Output> {
    poll_with(future, &Waker::from(Arc::new(Ignore)))
}

pub fn poll_with<F: Future>(future: Pin<&mut F>, waker: &Waker) -> Poll<F::Output> {
    future.poll(&mut Context::from_waker(waker))
}
