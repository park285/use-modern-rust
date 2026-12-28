#[expect(dead_code, reason = "reserved for debug builds and future diagnostics")]
fn debug_marker() -> &'static str {
    "marker"
}

#[allow(
    dead_code,
    reason = "only called under platform-specific configurations"
)]
fn platform_fallback() -> u8 {
    0
}
