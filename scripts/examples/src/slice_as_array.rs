pub fn parse_ipv4(bytes: &[u8]) -> Option<[u8; 4]> {
    bytes.as_array::<4>().copied()
}

pub fn mask_header(bytes: &mut [u8], mask: u8) -> bool {
    let Some(header) = bytes.as_mut_array::<4>() else {
        return false;
    };
    for byte in header {
        *byte ^= mask;
    }
    true
}
