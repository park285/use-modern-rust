pub fn strictly_increasing(values: &[i32]) -> bool {
    values
        .array_windows::<2>()
        .all(|[left, right]| left < right)
}
