use std::io::{self, Read, Write};

pub fn round_trip(payload: &[u8]) -> io::Result<Vec<u8>> {
    let (mut reader, mut writer) = io::pipe()?;
    writer.write_all(payload)?;
    drop(writer);
    let mut output = Vec::new();
    reader.read_to_end(&mut output)?;
    Ok(output)
}
