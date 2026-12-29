// Lists every in-scope type/const param (`T`) while excluding `limit`'s borrow.
// Needed in Edition 2024 (captures all lifetimes by default) or to pin captures across Editions.
pub fn take_prefix<'a, T>(
    items: &'a [T],
    limit: &usize,
) -> impl Iterator<Item = &'a T> + use<'a, T> {
    items.iter().take(*limit)
}

// Captures no lifetimes when the returned iterator owns all of its state.
pub fn count_up_to(limit: &usize) -> impl Iterator<Item = usize> + use<> {
    0..*limit
}
