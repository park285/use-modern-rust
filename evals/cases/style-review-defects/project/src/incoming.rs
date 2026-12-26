use std::cmp::min;
use std::task::{Context, Waker};

pub fn get_prefix(bytes: &[u8], count: usize) -> &[u8] {
    &bytes[..min(count, bytes.len())]
}

pub fn get_weekday_hours(hour: u8) -> bool {
    (9..=17).contains(&hour)
}

pub fn get_first(data: &[u8]) -> u8 {
    unsafe { *data.get_unchecked(0) }
}

pub fn get_probe_context() -> Context<'static> {
    Context::from_waker(Waker::noop())
}
