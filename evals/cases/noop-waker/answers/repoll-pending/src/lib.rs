#![no_std]

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};

pub fn probe<F: Future>(future: Pin<&mut F>) -> Poll<F::Output> {
    let mut future = future;
    loop {
        if let Poll::Ready(value) = poll_with(future.as_mut(), Waker::noop()) {
            return Poll::Ready(value);
        }
    }
}

pub fn poll_with<F: Future>(future: Pin<&mut F>, waker: &Waker) -> Poll<F::Output> {
    future.poll(&mut Context::from_waker(waker))
}
