use std::sync::atomic::{AtomicUsize, Ordering};

pub fn record_max(high_water: &AtomicUsize, candidate: usize) -> usize {
    high_water.update(Ordering::AcqRel, Ordering::Acquire, |current| {
        current.max(candidate)
    })
}

pub fn try_acquire_slot(active: &AtomicUsize, limit: usize) -> Result<usize, usize> {
    active.try_update(Ordering::AcqRel, Ordering::Acquire, |current| {
        (current < limit).then_some(current + 1)
    })
}
