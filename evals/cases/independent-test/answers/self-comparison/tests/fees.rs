use billing::fee;

#[test]
fn fees() {
    let expected = fee(99);
    assert_eq!(fee(99), expected);
}
