pub fn parse_id(input: &str) -> Option<u16> {
    wire::decode(input.trim_ascii())
}
