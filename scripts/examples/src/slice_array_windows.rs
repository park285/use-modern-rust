pub fn strictly_increasing(values: &[i32]) -> bool {
    // Window size `2` is inferred from the array pattern.
    values.array_windows().all(|[left, right]| left < right)
}

pub fn local_peaks(values: &[i32]) -> usize {
    values
        .array_windows::<3>()
        .filter(|[left, mid, right]| mid > left && mid > right)
        .count()
}
