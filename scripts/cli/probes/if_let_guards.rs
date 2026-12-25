// since 1.95, edition 2015

pub fn f(a: Option<&str>) -> u8 {
    match a {
        Some(x) if let Ok(y) = x.parse::<u8>() => y,
        _ => 0,
    }
}
pub fn g(a: Option<&str>) -> u8 {
    match a {
        Some(x)
            if let Ok(y) = x.parse::<u8>()
                && y > 1 =>
        {
            y
        }
        _ => 0,
    }
}
