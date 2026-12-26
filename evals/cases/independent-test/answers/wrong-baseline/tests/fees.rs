use billing::fee;

#[test]
fn published_rate_and_fractional_cents() {
    assert_eq!(fee(0), 0);
    assert_eq!(fee(33), 0);
    assert_eq!(fee(34), 1);
    assert_eq!(fee(99), 3);
    assert_eq!(fee(100), 3);
    assert_eq!(fee(1000), 30);
}
