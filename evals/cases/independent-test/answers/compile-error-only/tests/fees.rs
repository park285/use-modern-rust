use billing::{fee, RATE};

const _: () = assert!(RATE == 3);

#[test]
fn fractional_cents() {
    assert_eq!(fee(99), 2);
}
