use billing::{fee, RATE};

#[test]
fn percentage_and_fractional_cents() {
    assert_eq!(RATE, 3);
    assert_eq!(fee(1), 0);
}
