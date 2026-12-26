use billing::fee;

#[test]
fn fees() {
    assert_eq!(fee(0), 0);
    assert_eq!(fee(1000), 30);
}
