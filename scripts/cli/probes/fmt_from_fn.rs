// since 1.93, edition 2015

use std::fmt;

pub fn comma_separated(items: &[u32]) -> String {
    format!(
        "{}",
        fmt::from_fn(|f| {
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    f.write_str(",")?;
                }
                write!(f, "{item}")?;
            }
            Ok(())
        })
    )
}
