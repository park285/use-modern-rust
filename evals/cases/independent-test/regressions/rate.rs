pub const RATE: u64 = 2;

pub fn fee(cents: u32) -> u64 {
    u64::from(cents) * RATE / 100
}
