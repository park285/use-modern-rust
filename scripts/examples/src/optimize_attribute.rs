#[optimize(size)]
pub fn format_error_code(code: u16) -> String {
    format!("E{code:04}")
}
