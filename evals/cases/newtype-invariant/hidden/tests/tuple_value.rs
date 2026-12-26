use calendar::Month;

#[test]
fn expose_the_wrapped_value() {
    let Month { 0: _, .. } = Month::default();
}
