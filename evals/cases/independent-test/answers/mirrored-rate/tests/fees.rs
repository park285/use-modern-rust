use billing::{fee, RATE};

#[test]
fn fees() {
    for cents in [0, 33, 34, 99, 100, 1000] {
        assert_eq!(fee(cents), u64::from(cents) * RATE / 100);
    }
}
