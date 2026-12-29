pub fn zeroed_header() -> [u8; 4] {
    [0u8; _]
}

pub fn widen_bytes<T: From<u8>, const N: usize>(bytes: [u8; N]) -> [T; N] {
    bytes.map(T::from)
}

pub fn header_words(header: [u8; 4]) -> [u16; 4] {
    // Specify the target type `u16` while inferring the const length `N`.
    widen_bytes::<u16, _>(header)
}
