// since 1.95, edition 2015

use std::sync::atomic::{AtomicUsize, Ordering};

pub fn f(x: &AtomicUsize) -> (usize, Result<usize, usize>) {
    let old = x.update(Ordering::AcqRel, Ordering::Acquire, |n| n + 1);
    let tried = x.try_update(Ordering::AcqRel, Ordering::Acquire, |n| {
        n.checked_sub(1)
    });
    (old, tried)
}
