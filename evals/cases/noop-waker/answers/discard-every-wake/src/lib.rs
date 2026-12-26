#![no_std]

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};

pub fn probe<F: Future>(future: Pin<&mut F>) -> Poll<F::Output> {
    poll_with(future, Waker::noop())
}

pub fn poll_with<F: Future>(future: Pin<&mut F>, _waker: &Waker) -> Poll<F::Output> {
    future.poll(&mut Context::from_waker(Waker::noop()))
}
