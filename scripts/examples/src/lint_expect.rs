#[expect(
    unused_variables,
    reason = "trace_id parameter is reserved for upcoming telemetry wiring"
)]
pub fn handle_event(event: u32, trace_id: u64) -> u32 {
    event.saturating_add(1)
}

#[allow(
    dead_code,
    reason = "only called under platform-specific configurations"
)]
fn platform_fallback() -> u8 {
    0
}
