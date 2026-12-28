// since 1.88, edition 2015

pub fn chunks(bytes: &[u8]) -> (&[[u8; 4]], &[u8]) {
    let _ = bytes.as_rchunks::<4>();
    bytes.as_chunks::<4>()
}

pub fn chunks_mut(bytes: &mut [u8]) {
    let (head, _) = bytes.as_chunks_mut::<2>();
    if let Some(first) = head.first_mut() {
        first.swap(0, 1);
    }
    let (_, tail) = bytes.as_rchunks_mut::<2>();
    if let Some(last) = tail.last_mut() {
        last.swap(0, 1);
    }
}
