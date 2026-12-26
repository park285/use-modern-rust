use calendar::Month;

#[test]
fn bypass_validation() {
    let _ = Month { ..Month::default() };
}
