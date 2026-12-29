// Use `core::fmt::NumBuffer::new()` on Rust 1.98–1.99 (`std` re-export is 1.100; `Default` is 1.101).
use core::fmt::NumBuffer;

pub fn write_ids(ids: &[u64], line: &mut String) {
    let mut buffer = NumBuffer::new();
    for id in ids {
        line.push_str(id.format_into(&mut buffer));
        line.push('\n');
    }
}
