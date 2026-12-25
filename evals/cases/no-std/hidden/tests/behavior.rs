use wire_no_std::{Reader, skip_preamble, split_packet};

#[test]
fn reader_rewinds_on_partial_failure_and_advances_on_valid_pairs() {
    let mut reader = Reader::new(&[3, 0, 4, 5]);
    assert_eq!(reader.read_nonzero_pair(), None);
    assert_eq!(reader.position(), 0);

    let mut valid = Reader::new(&[7, 9, 1]);
    assert_eq!(valid.read_nonzero_pair(), Some((7, 9)));
    assert_eq!(valid.position(), 2);
    assert_eq!(valid.read_nonzero_pair(), None);
    assert_eq!(valid.position(), 2);
}

#[test]
fn packet_helpers_split_once_and_trim_single_preamble() {
    assert_eq!(
        split_packet(b"hdr:left:right"),
        Some((&b"hdr"[..], &b"left:right"[..]))
    );
    assert_eq!(split_packet(b"plain"), None);
    assert_eq!(skip_preamble(b"\xaa\xaa\x55", b"\xaa"), b"\xaa\x55");
    assert_eq!(skip_preamble(b"\x55", b"\xaa"), b"\x55");
}
