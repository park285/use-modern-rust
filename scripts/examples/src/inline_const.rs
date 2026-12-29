use std::mem::size_of;

pub fn empty_slots<T, const N: usize>() -> [Option<T>; N] {
    const {
        assert!(N > 0, "slot count must be non-zero");
        assert!(size_of::<T>() > 0, "zero-sized types are not supported");
    }
    [const { None }; N]
}
