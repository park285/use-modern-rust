// since 1.80, edition 2015

pub fn bucket(value: u8) -> u8 {
    match value {
        0..10 => 0,
        10..20 => 1,
        20.. => 2,
    }
}
