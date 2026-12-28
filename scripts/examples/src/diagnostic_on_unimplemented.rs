#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be encoded as `{Format}`",
    label = "missing `{Format}` encoder",
    note = "implement `Encode<{Format}>` for `{Self}`"
)]
pub trait Encode<Format> {
    fn encode(&self) -> String;
}

pub struct Text;

impl Encode<Text> for u32 {
    fn encode(&self) -> String {
        self.to_string()
    }
}
