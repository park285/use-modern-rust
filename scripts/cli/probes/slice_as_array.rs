// since 1.93, edition 2015

pub fn arrays<'a, 'b>(
    s: &'a [u8],
    m: &'b mut [u8],
) -> (Option<&'a [u8; 4]>, Option<&'b mut [u8; 4]>) {
    (s.as_array::<4>(), m.as_mut_array::<4>())
}
