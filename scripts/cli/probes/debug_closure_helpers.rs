// since 1.101, edition 2015

use std::fmt;

pub struct Sample(pub u8);

impl fmt::Debug for Sample {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sample")
            .field_with("v", |f| write!(f, "{:#x}", self.0))
            .finish()
    }
}

pub fn other_builders(f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_tuple("T").field_with(|f| f.write_str("x")).finish()?;
    f.debug_list().entry_with(|f| f.write_str("x")).finish()?;
    f.debug_set().entry_with(|f| f.write_str("x")).finish()?;
    f.debug_map()
        .key_with(|f| f.write_str("k"))
        .value_with(|f| f.write_str("v"))
        .finish()
}
