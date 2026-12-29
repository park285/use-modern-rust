// since 1.80, edition 2015

pub fn split(bytes: &[u8], mut_bytes: &mut [u8], text: &str, mut_text: &mut str) {
    let _ = bytes.split_at_checked(1);
    let _ = mut_bytes.split_at_mut_checked(1);
    let _ = text.split_at_checked(1);
    let _ = mut_text.split_at_mut_checked(1);
}
