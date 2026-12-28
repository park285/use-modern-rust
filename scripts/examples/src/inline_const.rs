pub fn empty_slots<T, const N: usize>() -> [Option<T>; N] {
    const {
        assert!(N > 0, "slot count must be non-zero");
    }
    [const { None }; N]
}
