use std::io::{self, PipeReader, Read, Write};
use std::process::{Command, Stdio};
use std::thread;

pub fn round_trip(payload: &[u8]) -> io::Result<Vec<u8>> {
    let (mut reader, mut writer) = io::pipe()?;
    // Write and drain concurrently so payloads larger than the OS pipe buffer do not deadlock.
    thread::scope(|scope| {
        let producer = scope.spawn(move || {
            writer.write_all(payload)?;
            drop(writer);
            Ok::<(), io::Error>(())
        });
        // Move `reader` into the scope and drop it before joining so an error or unwind
        // closes the read end and unblocks the writer with `BrokenPipe`.
        let mut output = Vec::new();
        let read_result = reader.read_to_end(&mut output);
        drop(reader);
        let write_result = producer.join().expect("pipe writer thread panicked");
        read_result?;
        write_result?;
        Ok(output)
    })
}

pub fn redirect_merged_output(command: &mut Command) -> io::Result<PipeReader> {
    let (reader, writer) = io::pipe()?;
    let stderr_writer = writer.try_clone()?;
    command
        .stdout(Stdio::from(writer))
        .stderr(Stdio::from(stderr_writer));
    Ok(reader)
}
