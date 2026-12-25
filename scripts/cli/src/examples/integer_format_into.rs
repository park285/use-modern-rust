use core::fmt::NumBuffer;

pub fn write_ids(ids: &[u64], line: &mut String) {
    let mut buffer = NumBuffer::new();
    for id in ids {
        line.push_str(id.format_into(&mut buffer));
        line.push('\n');
    }
}
