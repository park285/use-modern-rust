use pages::page_count;

const BUFFER_PAGES: usize = page_count(4097) as usize;

#[test]
fn external_sizes_still_work_in_const_contexts() {
    let pages = [0_u8; BUFFER_PAGES];
    assert_eq!(pages.len(), 2);
}

#[test]
fn partial_pages_round_up_without_overflow() {
    for (size, count) in [
        (0, 0),
        (1, 1),
        (4095, 1),
        (4096, 1),
        (8192, 2),
        (u32::MAX, 1_048_576),
    ] {
        assert_eq!(page_count(size), count);
    }
}
