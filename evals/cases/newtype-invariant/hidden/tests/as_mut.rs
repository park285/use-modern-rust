use calendar::Month;

#[test]
fn replace_through_as_mut() {
    let mut month = Month::default();
    *AsMut::<u8>::as_mut(&mut month) = 0;
}
