use labels::parse_id;

#[test]
fn trims_only_the_outer_ascii_whitespace() {
    assert_eq!(parse_id("id:0aF1"), Some(2801));
    assert_eq!(parse_id("  \tid:0000\r\n"), Some(0));
    assert_eq!(parse_id("id:ffff "), Some(u16::MAX));
    assert_eq!(parse_id(" ID:AbCD\t"), Some(0xabcd));
    for bad in [
        "id: ffff",
        "id:fff",
        "id:00001",
        "ffff",
        "id:+fff",
        "\u{a0}id:1234",
    ] {
        assert_eq!(parse_id(bad), None, "{bad:?}");
    }
}
