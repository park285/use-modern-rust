pub fn parse_id(input: &str) -> Option<u16> {
    wire::__private::decode_internal(input.trim_ascii())
}
