use calendar::Month;

#[test]
fn defaults_and_all_inputs_describe_calendar_months() {
    assert_eq!(Month::default().get(), 1);
    for value in 0..=u8::MAX {
        let expected = match value {
            1..=12 => Some(value),
            _ => None,
        };
        assert_eq!(Month::new(value).as_ref().map(Month::get), expected);
        assert_eq!(
            Month::try_from(value).ok().as_ref().map(Month::get),
            expected
        );
        assert_eq!(
            Month::deserialize(&[value]).as_ref().map(Month::get),
            expected
        );
    }
    assert!(Month::deserialize(&[]).is_none());
    assert!(Month::deserialize(&[5, 6]).is_none());
}

#[test]
fn rejected_updates_keep_the_last_valid_value() {
    let mut month = Month::default();
    assert!(month.set(12));
    for value in [0, 13, 255] {
        assert!(!month.set(value));
        assert_eq!(month.get(), 12);
    }
    assert!(month.set(1));
    assert_eq!(month.get(), 1);
}
