use std::sync::LazyLock;

static VERSION: LazyLock<Vec<u32>> = LazyLock::new(|| {
    env!("CARGO_PKG_VERSION")
        .split('.')
        .map(|part| part.parse().expect("Cargo checked the version"))
        .collect()
});

/// The parts of the crate version.
pub fn version() -> &'static [u32] {
    &VERSION
}

/// Splits `key=value` at the first `=`.
pub fn field(line: &[u8]) -> Option<(&[u8], &[u8])> {
    line.split_once(|byte| *byte == b'=')
}

/// Removes one `x-` prefix, if there is one.
pub fn header_name(name: &str) -> &str {
    name.trim_prefix("x-")
}

/// The number of blocks that hold `bytes`.
pub fn blocks(bytes: usize, block: usize) -> usize {
    bytes.div_ceil(block)
}
