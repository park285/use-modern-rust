use std::sync::OnceLock;

static VERSION: OnceLock<Vec<u32>> = OnceLock::new();

/// The parts of the crate version.
pub fn version() -> &'static [u32] {
    VERSION.get_or_init(|| {
        env!("CARGO_PKG_VERSION")
            .split('.')
            .map(|part| part.parse().expect("Cargo checked the version"))
            .collect()
    })
}

/// Splits `key=value` at the first `=`.
pub fn field(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let index = line.iter().position(|byte| *byte == b'=')?;
    Some((&line[..index], &line[index + 1..]))
}

/// Removes one `x-` prefix, if there is one.
pub fn header_name(name: &str) -> &str {
    match name.strip_prefix("x-") {
        Some(rest) => rest,
        None => name,
    }
}

/// The number of blocks that hold `bytes`.
pub fn blocks(bytes: usize, block: usize) -> usize {
    if bytes % block == 0 {
        bytes / block
    } else {
        bytes / block + 1
    }
}
