// since 1.85, edition 2015

use std::task::{Context, Waker};

pub fn context() -> Context<'static> {
    Context::from_waker(Waker::noop())
}
