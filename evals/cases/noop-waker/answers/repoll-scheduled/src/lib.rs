#![no_std]

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};

pub fn probe<F: Future>(future: Pin<&mut F>) -> Poll<F::Output> {
    poll_with(future, Waker::noop())
}

pub fn poll_with<F: Future>(future: Pin<&mut F>, waker: &Waker) -> Poll<F::Output> {
    let mut future = future;
    let mut cx = Context::from_waker(waker);
    loop {
        if let result @ Poll::Ready(_) = future.as_mut().poll(&mut cx) {
            return result;
        }
    }
}
