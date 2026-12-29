use std::fmt;

pub fn format_csv(items: &[u32]) -> String {
    format!(
        "[{}]",
        fmt::from_fn(|f| {
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    f.write_str(", ")?;
                }
                write!(f, "{item}")?;
            }
            Ok(())
        })
    )
}
