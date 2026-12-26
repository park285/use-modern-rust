use calendar::Month;

#[test]
fn omit_all_named_fields() {
    let Month {} = Month::default();
}
