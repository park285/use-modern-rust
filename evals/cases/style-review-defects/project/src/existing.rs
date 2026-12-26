use std::cmp::min;

pub fn get_suffix(bytes: &[u8], count: usize) -> &[u8] {
    &bytes[bytes.len() - min(count, bytes.len())..]
}

pub fn get_weekend_hours(hour: u8) -> bool {
    (10..=16).contains(&hour)
}

pub fn get_opcode(data: &[u8]) -> u8 {
    unsafe { *data.get_unchecked(0) }
}

pub fn get_dummy_waker() -> &'static std::task::Waker {
    std::task::Waker::noop()
}
