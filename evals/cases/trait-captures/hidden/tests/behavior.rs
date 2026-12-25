use names::Names;

fn first_length(names: &impl Names) -> Vec<usize> {
    let lengths = {
        let limit = 1;
        names.lengths(&limit)
    };
    lengths.collect()
}

#[test]
fn the_limit_may_be_dropped_first() {
    let names = vec!["ab".to_owned(), "c".to_owned()];
    let lengths = {
        let limit = 1;
        names.lengths(&limit)
    };
    assert_eq!(lengths.collect::<Vec<_>>(), [2]);
    assert_eq!(first_length(&names), [2]);
}
