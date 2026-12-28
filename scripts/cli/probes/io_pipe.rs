// since 1.87, edition 2015

use std::io;
use std::process::Stdio;

pub fn pair() -> io::Result<(Stdio, Stdio)> {
    let (reader, writer) = io::pipe()?;
    Ok((Stdio::from(reader), Stdio::from(writer)))
}
