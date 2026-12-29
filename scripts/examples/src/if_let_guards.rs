#[derive(Debug, Eq, PartialEq)]
pub enum PortSetting {
    Valid(u16),
    Invalid,
    Unset,
}

pub fn parse_port_setting(value: Option<&str>) -> PortSetting {
    match value {
        Some(raw)
            if let Ok(port) = raw.parse::<u16>()
                && port > 0 =>
        {
            PortSetting::Valid(port)
        }
        // Guard patterns do not count toward exhaustiveness; failed guards fall through here.
        Some(_) => PortSetting::Invalid,
        None => PortSetting::Unset,
    }
}
