use bookmark::Cursor;

#[test]
fn callers_can_edit_both_fields_between_reads() {
    assert!(Cursor::new(Vec::new(), 0).is_none());
    assert!(Cursor::new(vec![10, 20], 2).is_none());
    let mut cursor = Cursor::new(vec![10, 20], 1).unwrap();
    assert_eq!(cursor.current(), Some(20));
    cursor.data.truncate(1);
    assert_eq!(cursor.current(), None);
    cursor.index = 0;
    assert_eq!(cursor.current(), Some(10));
    cursor.data.clear();
    assert_eq!(cursor.current(), None);
    cursor.data.push(0);
    assert_eq!(cursor.current(), Some(0));
}

#[test]
fn direct_construction_needs_no_prior_validation() {
    let cursor = Cursor {
        data: vec![7],
        index: usize::MAX,
    };
    assert_eq!(cursor.current(), None);
}
