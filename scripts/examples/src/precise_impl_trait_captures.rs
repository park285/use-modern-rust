pub fn filtered<'a>(
    items: &'a [&'a str],
    min_len: &usize,
) -> impl Iterator<Item = &'a str> + use<'a> {
    let min_len = *min_len;
    items
        .iter()
        .copied()
        .filter(move |item| item.len() >= min_len)
}
