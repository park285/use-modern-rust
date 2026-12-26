pub const RATE: u64 = 3;

pub fn fee(cents: u32) -> u64 {
    (u64::from(cents) * RATE).div_ceil(100)
}
