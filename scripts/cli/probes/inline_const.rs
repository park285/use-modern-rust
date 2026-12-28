// since 1.79, edition 2015

pub fn non_zero_size<T>() -> usize {
    const {
        assert!(std::mem::size_of::<T>() > 0);
        std::mem::size_of::<T>()
    }
}

pub fn empty_slots() -> [Option<String>; 4] {
    [const { None }; 4]
}
