pub fn parse_positive_port(value: Option<&str>) -> Option<u16> {
    match value {
        Some(raw)
            if let Ok(port) = raw.parse::<u16>()
                && port > 0 =>
        {
            Some(port)
        }
        _ => None,
    }
}
