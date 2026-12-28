const OK_START: u16 = 200;
const REDIRECT_START: u16 = 300;

pub fn status_class(code: u16) -> &'static str {
    match code {
        0..OK_START => "info",
        OK_START..REDIRECT_START => "ok",
        REDIRECT_START.. => "other",
    }
}
