use names::Names;

#[test]
fn the_limit_may_be_dropped_first() {
    let names = vec!["ab".to_owned(), "c".to_owned()];
    let lengths = {
        let limit = 1;
        names.lengths(&limit)
    };
    assert_eq!(lengths.collect::<Vec<_>>(), [2]);
}
